//! `prepush COMMIT` (RC-03.1): runs the gate that [`crate::prepush`] describes, in the clone at `--root`, which belongs to the gate.
//!
//! Exits per §69.7: `0` the commit may be pushed (the receipt says `pass` or `open`); `2` bad usage; `5` it could not be judged; `8` a finding.

use super::{err, opt, print_json, validate_flags};
use crate::prepush::{self, GATE_REL, Gate, Lists, Names, STEPS, Step};
use crate::{milestone, receipt};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const NOTES: &str = "--ref=forl-gate";
/// Where the owner's rulings and budget amendments stand.
const OWNER: [&str; 2] = [
    "registries/owner_rulings.toml",
    "registries/loc_budget.toml",
];
/// A test program that runs longer than this is stopped. Then the commit is not judged, unless something else is found.
const LONGEST: Duration = Duration::from_secs(1200);
const SEEN: [(&str, &str); 3] = [
    ("CARGO_PROFILE_DEV_OPT_LEVEL", "1"),
    ("CARGO_PROFILE_DEV_OVERFLOW_CHECKS", "true"),
    ("CARGO_PROFILE_DEV_DEBUG_ASSERTIONS", "true"),
];
/// Every lint that judges a commit, by the name that an entry of the list has.
const LINTS: &[(&str, &[&str])] = &[
    ("deps", &["lint", "deps"]),
    ("check-deps", &["check-deps"]),
    ("unsafe", &["lint", "unsafe"]),
    ("milestone", &["lint", "milestone", "--build"]),
    ("close-reasons", &["lint", "close-reasons"]),
    ("refusals", &["lint", "refusals"]),
    ("registries", &["lint", "registries"]),
    ("gates", &["lint", "gates"]),
    ("docs", &["lint", "docs"]),
    ("goals", &["lint", "goals"]),
    ("lifts", &["lint", "lifts"]),
    ("caps", &["check-caps"]),
    ("claims", &["check-claims"]),
    ("libm", &["check-libm"]),
    ("scope", &["check-scope"]),
    ("budget-parity", &["check-budget-parity"]),
    ("loc", &["loc"]),
    ("volume-paths", &["scan", "volume-paths"]),
    ("one-asupersync", &["check", "one-asupersync"]),
];

type Fallible<T> = Result<T, String>;

/// One test program that cargo built.
struct Program {
    key: String,
    exe: PathBuf,
    folder: PathBuf,
}

struct Run {
    root: PathBuf,
    jobs: usize,
    base: String,
    commit: String,
    message: String,
    changed: Vec<String>,
    old: Gate,
    new: Gate,
    owner: BTreeSet<String>,
}

fn said(command: &mut Command) -> Fallible<(i32, String, String)> {
    let done = command
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{command:?}: {e}"))?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let exit = done.status.code().unwrap_or(-1);
    Ok((exit, text(&done.stdout), text(&done.stderr)))
}

fn git(root: &Path, args: &[&str]) -> Fallible<String> {
    let (exit, out, error) = said(Command::new("git").arg("-C").arg(root).args(args))?;
    match exit {
        0 => Ok(out),
        _ => Err(format!("git {}: {}", args.join(" "), error.trim())),
    }
}

fn cargo(root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(crate::check_deps::cargo());
    command.current_dir(root).args(args).envs(SEEN);
    command
}

/// Does this for all of them, `jobs` at a time and in this order, and gives the results in the same order.
fn beside<T: Send, R: Send>(jobs: usize, all: Vec<T>, work: impl Fn(T) -> R + Sync) -> Vec<R> {
    let (queue, done) = (
        Mutex::new(all.into_iter().enumerate()),
        Mutex::new(Vec::new()),
    );
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while let Some((at, one)) = { queue.lock().expect("no work panics").next() } {
                    let result = work(one);
                    done.lock().expect("no work panics").push((at, result));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("no work panics");
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, result)| result).collect()
}

/// The last lines of what a command said, for a finding.
fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

pub(super) fn prepush(args: &[String]) -> i32 {
    let Some((commit, flags)) = args
        .split_first()
        .filter(|(first, _)| !first.starts_with('-'))
    else {
        return err(
            "prepush: which commit? prepush COMMIT [--base REF] [--root CLONE] [--only STEP,…] [--jobs N] [--finish | --receipts]",
        );
    };
    let known = ["--base", "--root", "--only", "--jobs"];
    if let Err(code) = validate_flags("prepush", flags, &known, &["--finish", "--receipts"]) {
        return code;
    }
    let only: Option<Vec<String>> =
        opt(flags, "--only").map(|text| text.split(',').map(str::to_owned).collect());
    if let Some(step) = only
        .iter()
        .flatten()
        .find(|step| !STEPS.contains(&step.as_str()) && *step != "gate")
    {
        return err(&format!(
            "prepush: no step `{step}`; there are {}, and `gate` for the planted faults",
            STEPS.join(", ")
        ));
    }
    let jobs = opt(flags, "--jobs").map_or(Some(8), |n| n.parse().ok().filter(|n| *n > 0));
    let Some(jobs) = jobs else {
        return err("prepush: --jobs takes a number above 0");
    };
    let root = PathBuf::from(opt(flags, "--root").unwrap_or_else(|| ".".into()));
    let base = opt(flags, "--base").unwrap_or_else(|| "origin/main".into());
    let judged = if flags.iter().any(|flag| flag == "--receipts") {
        receipts(&root, &base, commit)
    } else if flags.iter().any(|flag| flag == "--finish") {
        finish(&root, commit, jobs)
    } else {
        judge(&root, &base, commit, only.as_deref(), jobs)
    };
    judged.unwrap_or_else(|error| {
        eprintln!("prepush: cannot judge this commit: {error}");
        5
    })
}

/// Holds the clone for one run. A run that a gate starts for a planted fault stands under the lock of its parent.
fn lock(root: &Path) -> Fallible<std::fs::File> {
    let path = root.join(git(root, &["rev-parse", "--git-path", "forl-gate.lock"])?.trim());
    let file = std::fs::File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.lock()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(file)
}

/// The clone's tree has to equal the commit's, with nothing beside it.
fn checkout(root: &Path, commit: &str) -> Fallible<()> {
    let clean = || match git(root, &["status", "--porcelain"])?.as_str() {
        "" => Ok(()),
        dirt => Err(format!("the gate's clone is not clean:\n{}", tail(dirt, 5))),
    };
    clean()?;
    git(root, &["checkout", "-q", "--detach", commit])?;
    clean()
}

fn prepare(root: &Path, base: &str, commit: &str, jobs: usize) -> Fallible<Run> {
    let id = |name: &str| {
        git(
            root,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{name}^{{commit}}"),
            ],
        )
        .map(|id| id.trim().to_owned())
    };
    let (base, commit) = (id(base)?, id(commit)?);
    let show = |at: &str, path: &str| git(root, &["show", &format!("{at}:{path}")]).ok();
    let new =
        show(&commit, GATE_REL).map_or(Ok(Gate::default()), |text| prepush::read_gate(&text))?;
    // The first commit that brings the gate has no older one to answer to.
    let old = show(&base, GATE_REL).map_or(Ok(new.clone()), |text| prepush::read_gate(&text))?;
    let range = format!("{base}..{commit}");
    let records: Vec<String> = git(root, &["ls-tree", "--name-only", &base, "docs/adr/"])?
        .lines()
        .filter(|path| path.starts_with("docs/adr/ADR-"))
        .filter_map(|path| show(&base, path))
        .collect();
    Ok(Run {
        root: root.to_owned(),
        jobs,
        message: git(root, &["log", "--format=%B", &range])?,
        changed: git(
            root,
            &["diff", "--name-only", "--no-renames", &base, &commit],
        )?
        .lines()
        .map(str::to_owned)
        .collect(),
        owner: OWNER
            .iter()
            .filter_map(|path| show(&base, path))
            .flat_map(|rows| prepush::ruled(&rows, &records))
            .collect(),
        base,
        commit,
        old,
        new,
    })
}

fn judge(
    root: &Path,
    base: &str,
    commit: &str,
    only: Option<&[String]>,
    jobs: usize,
) -> Fallible<i32> {
    let root = &std::fs::canonicalize(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let _held = if only.is_none() {
        Some(lock(root)?)
    } else {
        None
    };
    let run = prepare(root, base, commit, jobs)?;
    let wanted = |step: &str| only.is_none_or(|steps| steps.iter().any(|one| one == step));
    let known = wanted("tests").then(|| run.lists_of_base()).transpose()?;
    checkout(root, &run.commit)?;
    let (mut steps, mut tests) = (Vec::new(), Tests::default());
    for name in STEPS.into_iter().filter(|step| wanted(step)) {
        let begin = Instant::now();
        let findings = match name {
            "rules" => run.rules(only.is_none())?,
            "format" => run.format()?,
            "clippy" => run.clippy()?,
            "lints" => run.lints()?,
            _ => run.tests(known.as_ref().expect("read above"), &mut tests)?,
        };
        steps.push(Step {
            name,
            tenths: begin.elapsed().as_millis() as u64 / 100,
            findings,
        });
        let step = steps.last().expect("just pushed");
        eprintln!(
            "{name}: {} findings in {}.{} s",
            step.findings.len(),
            step.tenths / 10,
            step.tenths % 10
        );
        step.findings
            .iter()
            .for_each(|finding| eprintln!("  {finding}"));
        if name == "clippy"
            && step
                .findings
                .iter()
                .any(|finding| finding.starts_with("does not compile"))
        {
            break;
        }
    }
    tests.ended(steps.iter().any(|step| !step.findings.is_empty()))?;
    if only.is_none() {
        // A planted fault is judged against this commit, so its receipt has to stand first.
        run.write_receipt("open", &steps, &tests)?;
    }
    let lighter = prepush::raised(&run.old, &run.new, &BTreeSet::new()).is_empty()
        && run.old.defects == run.new.defects;
    let due = only.is_some()
        || prepush::touches_gate(&run.changed, lighter)
            && steps.iter().all(|step| step.findings.is_empty());
    if wanted("gate") && due {
        let begin = Instant::now();
        let findings = run.prove()?;
        findings.iter().for_each(|finding| eprintln!("  {finding}"));
        steps.push(Step {
            name: "gate",
            tenths: begin.elapsed().as_millis() as u64 / 100,
            findings,
        });
    }
    let verdict = prepush::verdict(&steps, &tests.waiting);
    if only.is_none() {
        run.write_receipt(verdict, &steps, &tests)?;
    }
    print_json(
        &json!({"commit": run.commit, "base": run.base, "verdict": verdict, "waiting": tests.waiting}),
    );
    eprintln!("{verdict}: {} on {}", run.commit, &run.base[..12]);
    Ok(if verdict == "fail" { 8 } else { 0 })
}

/// What the test step leaves for the receipt.
#[derive(Default)]
struct Tests {
    scope: BTreeSet<String>,
    lists: Lists,
    /// Tenths of a second by program.
    took: BTreeMap<String, u64>,
    /// Failed beside others and passed alone.
    twice: Vec<String>,
    waiting: Vec<String>,
    /// Stopped by the clock before any of its tests had failed.
    stopped: Vec<String>,
}

impl Tests {
    /// No receipt is written over a program that nobody has seen to its end.
    fn ended(&self, red: bool) -> Fallible<()> {
        if red || self.stopped.is_empty() {
            return Ok(());
        }
        Err(format!("the clock stopped {}", self.stopped.join("; ")))
    }
}

impl Run {
    fn rules(&self, whole: bool) -> Fallible<Vec<String>> {
        let mut found = prepush::raised(&self.old, &self.new, &self.owner);
        if whole
            && git(
                &self.root,
                &["merge-base", "--is-ancestor", &self.base, &self.commit],
            )
            .is_err()
        {
            found.push(format!("it does not stand on {}", self.base));
        }
        let files = git(
            &self.root,
            &[
                "ls-files",
                "--",
                "Cargo.toml",
                "*/Cargo.toml",
                "*.cargo/config*",
            ],
        )?;
        for path in files.lines() {
            let text = std::fs::read_to_string(self.root.join(path))
                .map_err(|e| format!("{path}: {e}"))?;
            found.extend(prepush::weakened(path, &text));
        }
        let was = |path: &str| {
            git(&self.root, &["show", &format!("{}:{path}", self.base)]).unwrap_or_default()
        };
        let is = |path: &str| std::fs::read_to_string(self.root.join(path)).unwrap_or_default();
        let mut less = prepush::lowered(&was("Cargo.toml"), &is("Cargo.toml"));
        less.extend(
            self.changed
                .iter()
                .filter(|path| prepush::is_rule(path))
                .cloned(),
        );
        less.retain(|entry| !self.owner.contains(entry));
        found.extend(less.iter().map(|entry| {
            format!("`{entry}` decides how commits are judged, and only the owner may change it")
        }));
        let mut silenced: BTreeMap<&str, [u64; 2]> = BTreeMap::new();
        for path in self.changed.iter().filter(|path| path.ends_with(".rs")) {
            if let Some(own) = prepush::folder_crate(path) {
                let counts = silenced.entry(own).or_default();
                counts[0] += prepush::silenced(&was(path));
                counts[1] += prepush::silenced(&is(path));
            }
        }
        found.extend(silenced.iter().filter(|(_, [was, is])| is > was).map(|(own, [was, is])| {
            format!("{own}: {is} attributes in the changed files let a group of lints pass, or one of clippy's without a `reason`; there were {was}")
        }));
        Ok(found)
    }

    fn format(&self) -> Fallible<Vec<String>> {
        let (exit, out, error) = said(&mut cargo(
            &self.root,
            &["fmt", "--all", "--", "--check", "-l"],
        ))?;
        let entry = |line: &str| {
            // A test that takes in an example is named by a path through `..`.
            let path = std::fs::canonicalize(line.trim()).ok()?;
            Some((
                format!("format {}", path.strip_prefix(&self.root).ok()?.display()),
                1,
            ))
        };
        let found: BTreeMap<String, u64> = out.lines().filter_map(entry).collect();
        if (exit != 0) == found.is_empty() {
            return Err(format!(
                "cargo fmt: exit {exit}, {} files named: {}",
                found.len(),
                tail(&error, 3)
            ));
        }
        Ok(prepush::compare("format", &self.new.allowed, &found))
    }

    /// Clippy compiles every target, so a commit that does not compile stops here.
    fn clippy(&self) -> Fallible<Vec<String>> {
        let args = [
            "clippy",
            "--all-targets",
            "--locked",
            "--keep-going",
            "--message-format=json",
        ];
        let members = self.members()?;
        let all = members.iter().map(|member| member.name.clone()).collect();
        let late = prepush::late_features(&members, &all);
        let (mut exit, mut out, mut error) = said(cargo(&self.root, &args).arg("--workspace"))?;
        // Code behind a late feature is not in that build. Its crates are read once more with the feature.
        for (name, feature) in late.iter().filter_map(|late| late.split_once('/')) {
            let mut again = cargo(&self.root, &args);
            let (code, rows, words) = said(again.args(["-p", name, "--features", feature]))?;
            exit |= code;
            out += &rows;
            error += &words;
        }
        let (mut found, mut seen, mut broken) = (BTreeMap::new(), BTreeSet::new(), Vec::new());
        for row in out
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        {
            let note = &row["message"];
            let level = note["level"].as_str().unwrap_or("");
            let Some(place) = note["spans"]
                .as_array()
                .and_then(|spans| spans.iter().find(|span| span["is_primary"] == true))
            else {
                continue;
            };
            let at = format!(
                "{}:{}:{}",
                place["file_name"].as_str().unwrap_or("?"),
                place["line_start"],
                place["column_start"]
            );
            let code = note["code"]["code"].as_str().unwrap_or("");
            // A file that several targets share is judged once for each of them.
            if !seen.insert((at.clone(), code.to_owned(), level.to_owned())) {
                continue;
            }
            // Some of clippy's own lints end as errors, in code that compiles.
            let own = code.starts_with("clippy::");
            if level == "error" && !own {
                broken.push(format!(
                    "does not compile: {code} {at}: {}",
                    note["message"].as_str().unwrap_or("")
                ));
            } else if level == "warning" || own {
                let name = milestone::name_of_package_id(row["package_id"].as_str().unwrap_or(""));
                *found.entry(format!("clippy {name}")).or_insert(0) += 1;
                eprintln!("  {level}: {code} {at}");
            }
        }
        if exit != 0
            && broken.is_empty()
            && !seen
                .iter()
                .any(|(_, code, level)| level == "error" && code.starts_with("clippy::"))
        {
            broken.push(format!("does not compile: {}", tail(&error, 6)));
        }
        broken.truncate(12);
        broken.extend(prepush::compare("clippy", &self.new.allowed, &found));
        Ok(broken)
    }

    fn lints(&self) -> Fallible<Vec<String>> {
        let exe = self.own_xtask()?;
        let range = format!("{}..{}", self.base, self.commit);
        let commits = ["lint", "commits", &range];
        let all = LINTS
            .iter()
            .map(|(name, args)| (*name, *args))
            .chain([("commits", &commits[..])]);
        let mut found = BTreeMap::new();
        let all: Vec<(&str, &[&str])> = all.collect();
        let ends = beside(self.jobs, all.clone(), |(_, args)| {
            said(Command::new(&exe).current_dir(&self.root).args(args))
        });
        for ((name, _), end) in all.iter().zip(ends) {
            let (exit, out, error) = end?;
            if exit == 0 {
                continue;
            }
            let rows = out
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok());
            let findings: Vec<Value> = rows.filter(|row| row["kind"] == "finding").collect();
            // README's status block goes stale whenever a bead changes. The nightly run reports that, and no push waits for it.
            let stale = findings
                .iter()
                .filter(|row| row["lint_id"] == "docs/stale-block")
                .count();
            if stale > 0 && stale == findings.len() {
                eprintln!(
                    "  README's status block is stale: `xtask lint docs --write` makes it again"
                );
                continue;
            }
            // A lint that refuses to run, or says nothing countable, counts as one.
            let count = (findings.len() - stale).max(1) as u64;
            let entry = format!("lint {name}");
            if self.new.allowed.get(&entry) != Some(&count) {
                eprintln!("{}", tail(&error, 8));
            }
            found.insert(entry, count);
        }
        Ok(prepush::compare("lint", &self.new.allowed, &found))
    }

    /// The commit's own `xtask`. If the commit changes it, [`Self::prove`] holds it to the faults of `origin/main`.
    fn own_xtask(&self) -> Fallible<PathBuf> {
        let built = built(&mut cargo(
            &self.root,
            &["build", "--locked", "-p", "xtask", "--message-format=json"],
        ))?;
        let found = built.iter().filter(|row| row["target"]["name"] == "xtask");
        let exe = found
            .filter_map(|row| row["executable"].as_str())
            .next_back();
        exe.map(PathBuf::from)
            .ok_or_else(|| "cargo built no xtask".into())
    }

    fn members(&self) -> Fallible<Vec<milestone::WsPkg>> {
        let meta = milestone::metadata_no_deps(&self.root).map_err(|(_, error)| error)?;
        milestone::members_from_metadata(&meta)
    }

    /// The crates whose sources name a changed file, or a folder that it is in.
    fn readers(&self) -> Fallible<BTreeSet<String>> {
        let [words, bare] = prepush::mentions(&self.changed);
        let opens = self.naming(&prepush::OPENS.map(str::to_owned).into())?;
        let listed = self.naming(&bare)?;
        Ok(self
            .naming(&words)?
            .into_iter()
            .chain(listed.intersection(&opens).cloned())
            .collect())
    }

    /// The crates whose sources hold one of these words.
    fn naming(&self, words: &BTreeSet<String>) -> Fallible<BTreeSet<String>> {
        if words.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut command = Command::new("git");
        command.arg("-C").arg(&self.root).args(["grep", "-l", "-F"]);
        command.args(words.iter().flat_map(|word| ["-e", word.as_str()]));
        let (exit, out, error) = said(command.args(["--", "crates/*.rs", "xtask/*.rs"]))?;
        if exit > 1 {
            return Err(format!("git grep: {}", error.trim()));
        }
        Ok(out
            .lines()
            .filter_map(prepush::folder_crate)
            .map(str::to_owned)
            .collect())
    }

    /// The tests of `origin/main`: from its receipt, or built and listed here.
    fn lists_of_base(&self) -> Fallible<Lists> {
        if let Some(lists) = receipt_of(&self.root, &self.base)
            .and_then(|receipt| prepush::lists_from_json(&receipt["lists"]))
        {
            return Ok(lists);
        }
        eprintln!(
            "no receipt of {}: its tests are built and listed first",
            &self.base[..12]
        );
        self.build_lists().or_else(|error| {
            // Main itself is broken, and this commit may be what mends it.
            let older = git(
                &self.root,
                &["rev-list", "--first-parent", "--max-count=500", &self.base],
            )?;
            let lists = |commit: &str| {
                receipt_of(&self.root, commit)
                    .and_then(|receipt| prepush::lists_from_json(&receipt["lists"]))
            };
            let (commit, lists) = older
                .lines()
                .find_map(|commit| Some((commit, lists(commit)?)))
                .ok_or(error)?;
            eprintln!(
                "{} does not build: the tests are held to those of {}",
                &self.base[..12],
                &commit[..12]
            );
            Ok(lists)
        })
    }

    fn build_lists(&self) -> Fallible<Lists> {
        checkout(&self.root, &self.base)?;
        let all: BTreeSet<String> = self
            .members()?
            .into_iter()
            .map(|member| member.name)
            .collect();
        let programs = self.programs(&all)?;
        let mut lists = self.names(&programs)?;
        lists.extend(self.documented(&all)?);
        Ok(lists)
    }

    fn names(&self, programs: &[Program]) -> Fallible<Lists> {
        let list = |program: &Program, args: &[&str]| match start(program, args)? {
            (Some(0), text) => Ok(prepush::listed(&text)),
            (exit, text) => Err(format!(
                "{} --list: exit {exit:?}: {}",
                program.key,
                tail(&text, 3)
            )),
        };
        let one = |program: &Program| {
            let (all, ignored) = (
                list(program, &["--list"])?,
                list(program, &["--list", "--ignored"])?,
            );
            Ok((
                program.key.clone(),
                Names {
                    run: all.difference(&ignored).cloned().collect(),
                    ignored,
                },
            ))
        };
        beside(self.jobs, programs.iter().collect(), one)
            .into_iter()
            .collect()
    }

    /// `cargo test --doc` for those of these crates that have a library with documentation of its own to test.
    fn doc_command(&self, crates: &BTreeSet<String>, args: &[&str]) -> Option<Command> {
        let with = |name: &&String| {
            *name != "xtask" && self.root.join(format!("crates/{name}/src/lib.rs")).exists()
        };
        let mut command = cargo(&self.root, &["test", "--doc", "--locked", "--no-fail-fast"]);
        let named: Vec<&String> = crates.iter().filter(with).collect();
        command.args(named.iter().flat_map(|name| ["-p", name.as_str()]));
        command.arg("--").args(args);
        (!named.is_empty()).then_some(command)
    }

    fn documented(&self, crates: &BTreeSet<String>) -> Fallible<Lists> {
        let Some(mut command) = self.doc_command(crates, &["--list"]) else {
            return Ok(Lists::new());
        };
        match said(&mut command)? {
            (0, out, _) => Ok(prepush::documented(&out)),
            (exit, _, error) => Err(format!(
                "cargo test --doc -- --list: exit {exit}: {}",
                tail(&error, 3)
            )),
        }
    }

    /// Builds the tests of these crates, the documentation's among them.
    fn programs(&self, crates: &BTreeSet<String>) -> Fallible<Vec<Program>> {
        let late = prepush::late_features(&self.members()?, crates);
        let (mut rows, mut found) = (Vec::new(), Vec::new());
        for (words, mark) in prepush::builds(crates, &late) {
            if !words.is_empty() {
                let args = ["test", "--no-run", "--locked", "--message-format=json"];
                let made = built(cargo(&self.root, &args).args(words))?;
                rows.extend(made.into_iter().map(|row| (row, mark)));
            }
        }
        let tests = rows
            .iter()
            .filter(|(row, _)| row["profile"]["test"] == true);
        for (row, mark) in tests {
            let word = |value: &Value| value.as_str().unwrap_or("").to_owned();
            let Some(exe) = row["executable"].as_str() else {
                continue;
            };
            let krate = milestone::name_of_package_id(&word(&row["package_id"]));
            let name = match word(&row["target"]["kind"][0]).as_str() {
                "test" => word(&row["target"]["name"]),
                "lib" => "lib".into(),
                kind => format!("{kind}-{}", word(&row["target"]["name"])),
            };
            let folder = PathBuf::from(word(&row["manifest_path"]));
            found.push(Program {
                key: format!("{krate}/{name}{mark}"),
                exe: exe.into(),
                folder: folder.parent().unwrap_or(&self.root).to_owned(),
            });
        }
        found.sort_by(|a, b| a.key.cmp(&b.key));
        Ok(found)
    }

    fn tests(&self, old: &Lists, out: &mut Tests) -> Fallible<Vec<String>> {
        out.scope = prepush::scope(&self.changed, &self.readers()?, &self.members()?);
        let programs = self.programs(&out.scope)?;
        // A crate that is gone is listed no more, and its tests are missed like any other.
        let members: BTreeSet<String> = self
            .members()?
            .into_iter()
            .map(|member| member.name)
            .collect();
        let crate_of = |program: &String| program.split('/').next().unwrap_or("").to_owned();
        let mut listed = out.scope.clone();
        listed.extend(
            old.keys()
                .map(crate_of)
                .filter(|name| !members.contains(name)),
        );
        out.lists = old.clone();
        out.lists
            .retain(|program, _| !listed.contains(&crate_of(program)));
        out.lists.extend(self.names(&programs)?);
        out.lists.extend(self.documented(&out.scope)?);
        let mut found = prepush::vanished(old, &out.lists, &listed, &self.message, &self.owner);
        // A slow program waits, unless the commit changes the crate that it tests.
        let mine: BTreeSet<&str> = self
            .changed
            .iter()
            .filter_map(|path| prepush::folder_crate(path))
            .collect();
        let waits = |program: &&Program| {
            let own = program.key.split('/').next().unwrap_or("");
            self.new.slow.contains_key(&program.key)
                && self.old.slow.contains_key(&program.key)
                && !mine.contains(own)
        };
        out.waiting = programs
            .iter()
            .filter(waits)
            .map(|program| program.key.clone())
            .collect();
        let now: Vec<&Program> = programs.iter().filter(|program| !waits(program)).collect();
        found.extend(self.play(now, out)?);
        found.extend(self.documentation(&out.scope)?);
        Ok(found)
    }

    /// Runs programs beside each other, the longest first, and once more alone what failed.
    fn play(&self, mut programs: Vec<&Program>, out: &mut Tests) -> Fallible<Vec<String>> {
        let before = receipt_of(&self.root, &self.base)
            .map_or(Value::Null, |receipt| receipt["took"].clone());
        programs
            .sort_by_key(|program| std::cmp::Reverse(before[&program.key].as_u64().unwrap_or(0)));
        let ends = beside(self.jobs, programs, |program| {
            let begin = Instant::now();
            (program, start(program, &[]), begin.elapsed())
        });
        let mut found = Vec::new();
        for (program, ended, took) in ends {
            let (exit, text) = ended?;
            out.took
                .insert(program.key.clone(), took.as_millis() as u64 / 100);
            let names = &out.lists[&program.key];
            let ran = prepush::ran(&text, names);
            if exit == Some(0) && ran.whole && ran.failed.is_empty() {
                continue;
            }
            let so_far = prepush::passed_so_far(&text);
            if let (None, true, Some(passed)) = (exit, took > LONGEST, so_far) {
                let (of, seconds) = (names.run.len(), took.as_secs());
                let stopped = format!(
                    "{} after {seconds} s, when {passed} of its {of} tests had passed",
                    program.key
                );
                eprintln!("  not judged, the clock stopped {stopped}");
                out.stopped.push(stopped);
                continue;
            }
            if ran.whole && !ran.failed.is_empty() {
                let failed: Vec<&str> = ran.failed.iter().map(String::as_str).collect();
                let (again, _) = start(
                    program,
                    &[&["--exact", "--test-threads=1"], &failed[..]].concat(),
                )?;
                if again == Some(0) {
                    out.twice
                        .push(format!("{}: {}", program.key, failed.join(", ")));
                    eprintln!(
                        "  failed beside others and passed alone: {} {}",
                        program.key,
                        failed.join(", ")
                    );
                    continue;
                }
                found.extend(
                    failed
                        .iter()
                        .map(|test| format!("test {}::{test} fails", program.key)),
                );
            } else {
                found.push(format!(
                    "test {}: exit {exit:?}, {} passed of {}: {}",
                    program.key,
                    ran.passed,
                    names.run.len(),
                    tail(&text, 4)
                ));
            }
        }
        found.sort();
        Ok(found)
    }

    fn documentation(&self, crates: &BTreeSet<String>) -> Fallible<Vec<String>> {
        let Some(mut command) = self.doc_command(crates, &[]) else {
            return Ok(Vec::new());
        };
        let (exit, out, error) = said(&mut command)?;
        let failed: Vec<&str> = out
            .lines()
            .filter(|line| line.starts_with("test ") && line.ends_with("FAILED"))
            .collect();
        Ok(if exit == 0 && failed.is_empty() {
            Vec::new()
        } else {
            vec![format!(
                "test documentation: exit {exit}: {} {}",
                failed.join("; "),
                tail(&error, 3)
            )]
        })
    }

    /// Plants every fault of the older gate into this commit, and asks this commit's gate about each.
    fn prove(&self) -> Fallible<Vec<String>> {
        let exe = self.own_xtask()?;
        let own = exe.with_file_name("xtask-judged");
        std::fs::copy(&exe, &own).map_err(|e| format!("{}: {e}", own.display()))?;
        let mut found = Vec::new();
        let asks = |commit: &str, only: &str| {
            let args = [
                "prepush",
                commit,
                "--base",
                &self.commit,
                "--only",
                only,
                "--root",
            ];
            said(Command::new(&own).args(args).arg(&self.root))
        };
        // One that refuses everything would notice every fault, and nothing could be pushed any more, its repair included.
        let (exit, _, error) = asks(&self.commit, &STEPS.join(","))?;
        if exit != 0 {
            return Ok(vec![format!(
                "this commit's gate does not pass its own commit: exit {exit}, {}",
                tail(&error, 3)
            )]);
        }
        for (i, defect) in self.old.defects.iter().enumerate() {
            let path = self.root.join(&defect.file);
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", defect.file))?;
            let what = format!(
                "fault {} of {GATE_REL} ({}, {})",
                i + 1,
                defect.step,
                defect.file
            );
            if text.matches(&defect.find).count() != 1 {
                found.push(format!("{what} no longer fits its file"));
                continue;
            }
            std::fs::write(&path, text.replace(&defect.find, &defect.put))
                .map_err(|e| format!("{}: {e}", defect.file))?;
            let who = [
                "-c",
                "user.name=forl-gate",
                "-c",
                "user.email=gate@localhost",
                "-c",
                "core.hooksPath=/dev/null",
            ];
            git(
                &self.root,
                &[
                    &who[..],
                    &["commit", "-q", "-a", "-m", "no-bead: a planted fault"],
                ]
                .concat(),
            )?;
            let planted = git(&self.root, &["rev-parse", "HEAD"])?.trim().to_owned();
            let (exit, _, error) = asks(&planted, &defect.step)?;
            eprintln!("  planted {}: exit {exit}", i + 1);
            if exit != 8 {
                found.push(format!(
                    "this commit's gate does not refuse {what}: exit {exit}, {}",
                    tail(&error, 3)
                ));
            }
            checkout(&self.root, &self.commit)?;
        }
        Ok(found)
    }

    fn write_receipt(&self, verdict: &str, steps: &[Step], tests: &Tests) -> Fallible<()> {
        let rustc = said(Command::new("rustc").arg("-vV"))?.1;
        let field = |key: &str| receipt::rustc_field(&rustc, key).unwrap_or("?").to_owned();
        // Without the test step there is nothing to say about the tests, and no lists that a later commit could be held to.
        let lists = if steps.iter().any(|step| step.name == "tests") {
            prepush::lists_to_json(&tests.lists)
        } else {
            Value::Null
        };
        let row = |step: &Step| json!({"step": step.name, "tenths": step.tenths, "findings": step.findings});
        let out = json!({
            "schema": prepush::SCHEMA, "commit": self.commit, "base": self.base, "verdict": verdict,
            "host": field("host"), "rustc": field("commit-hash"), "utc": crate::roster::utc(now()), "at": now(),
            "steps": steps.iter().map(row).collect::<Vec<_>>(), "scope": tests.scope, "waiting": tests.waiting,
            "failed_once": tests.twice, "took": tests.took, "lists": lists,
        });
        note(&self.root, &self.commit, &out)
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

fn note(root: &Path, commit: &str, receipt: &Value) -> Fallible<()> {
    let path = root.join(git(root, &["rev-parse", "--git-path", "forl-gate.json"])?.trim());
    std::fs::write(&path, format!("{receipt}\n"))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let who = [
        "-c",
        "user.name=forl-gate",
        "-c",
        "user.email=gate@localhost",
    ];
    let file = path.display().to_string();
    git(
        root,
        &[
            &who[..],
            &["notes", NOTES, "add", "-f", "-F", &file, commit],
        ]
        .concat(),
    )
    .map(drop)
}

fn receipt_of(root: &Path, commit: &str) -> Option<Value> {
    let text = git(root, &["notes", NOTES, "show", commit]).ok()?;
    serde_json::from_str(&text).ok()
}

/// The artifacts that a cargo command names. A build that fails is an error here: clippy has compiled the same code before.
fn built(command: &mut Command) -> Fallible<Vec<Value>> {
    let (exit, out, error) = said(command)?;
    if exit != 0 {
        let said = prepush::errors(&out).join("\n");
        return Err(format!(
            "{command:?}: exit {exit}: {}\n{said}",
            tail(&error, 6)
        ));
    }
    let rows = out
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    Ok(rows
        .filter(|row| row["reason"] == "compiler-artifact")
        .collect())
}

/// Runs a test program as cargo would: in its crate's folder. Gives its exit and all it said.
fn start(program: &Program, args: &[&str]) -> Fallible<(Option<i32>, String)> {
    let failed = |e: std::io::Error| format!("{}: {e}", program.key);
    let (mut from, into) = std::io::pipe().map_err(failed)?;
    let mut command = Command::new(&program.exe);
    command
        .current_dir(&program.folder)
        .args(args)
        .envs(SEEN)
        .env("CARGO_MANIFEST_DIR", &program.folder);
    command
        .stdin(Stdio::null())
        .stdout(into.try_clone().map_err(failed)?)
        .stderr(into);
    let mut child = command.spawn().map_err(failed)?;
    drop(command);
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        from.read_to_end(&mut bytes)
            .map(|_| String::from_utf8_lossy(&bytes).into_owned())
    });
    let begin = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(failed)? {
            break status;
        }
        if begin.elapsed() > LONGEST {
            child.kill().map_err(failed)?;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let text = reader
        .join()
        .map_err(|_| format!("{}: its output could not be read", program.key))?
        .map_err(failed)?;
    Ok((status.code(), text))
}

/// Prints what the receipts say of the commits after `base`, up to `commit`. One that has none, failed, or waits for more than a day is a finding.
fn receipts(root: &Path, base: &str, commit: &str) -> Fallible<i32> {
    let mut red = false;
    for line in git(
        root,
        &["log", "--format=%H %ct", &format!("{base}..{commit}")],
    )?
    .lines()
    {
        let (id, at) = line.split_once(' ').ok_or("git log gave no time")?;
        let receipt = receipt_of(root, id);
        let begun = receipt
            .as_ref()
            .and_then(|receipt| receipt["at"].as_u64())
            .or(at.parse().ok())
            .unwrap_or(0);
        let hours = now().saturating_sub(begun) / 3600;
        let word = receipt.as_ref().map_or("none", |receipt| {
            receipt["verdict"].as_str().unwrap_or("none")
        });
        let finding = match word {
            "pass" => false,
            "open" => hours >= 24,
            _ => true,
        };
        red |= finding;
        let host = receipt
            .as_ref()
            .map_or(Value::Null, |receipt| receipt["host"].clone());
        print_json(
            &json!({"commit": id, "verdict": word, "host": host, "hours": hours, "finding": finding}),
        );
    }
    Ok(if red { 8 } else { 0 })
}

/// Runs what a receipt still waits for, and closes it.
fn finish(root: &Path, commit: &str, jobs: usize) -> Fallible<i32> {
    let root = &std::fs::canonicalize(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let _held = lock(root)?;
    let commit = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{commit}^{{commit}}"),
        ],
    )?
    .trim()
    .to_owned();
    let mut receipt = receipt_of(root, &commit).ok_or("it has no receipt")?;
    let waiting: BTreeSet<String> = receipt["waiting"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    let base = receipt["base"]
        .as_str()
        .ok_or("its receipt names no base")?
        .to_owned();
    let run = prepare(root, &base, &commit, jobs)?;
    checkout(root, &commit)?;
    let crates = waiting
        .iter()
        .filter_map(|program| program.split('/').next())
        .map(str::to_owned)
        .collect();
    let programs = run.programs(&crates)?;
    let mut tests = Tests {
        lists: prepush::lists_from_json(&receipt["lists"]).ok_or("its receipt lists no tests")?,
        ..Tests::default()
    };
    let begin = Instant::now();
    let findings = run.play(
        programs
            .iter()
            .filter(|program| waiting.contains(&program.key))
            .collect(),
        &mut tests,
    )?;
    tests.ended(!findings.is_empty())?;
    let step = json!({"step": "slow tests", "tenths": begin.elapsed().as_millis() as u64 / 100, "findings": findings});
    receipt["steps"]
        .as_array_mut()
        .ok_or("its receipt has no steps")?
        .push(step);
    let red = receipt["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|step| {
            step["findings"]
                .as_array()
                .is_some_and(|all| !all.is_empty())
        });
    receipt["verdict"] = if red { "fail" } else { "pass" }.into();
    receipt["waiting"] = json!([]);
    note(root, &commit, &receipt)?;
    findings.iter().for_each(|finding| eprintln!("  {finding}"));
    eprintln!("{}: {commit}", receipt["verdict"].as_str().unwrap_or("?"));
    Ok(if red { 8 } else { 0 })
}
