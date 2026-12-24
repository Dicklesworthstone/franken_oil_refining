//! `xtask readme-examples`: README's example commands as a golden regression (RC-04).
//!
//! README teaches the project with `cargo run … --example …` commands and says in prose what comes out of them. This holds three things together:
//!
//! - the commands, read from README itself, so that none can be forgotten;
//! - [`OUTPUTS_REL`]: what each command prints and how it ends. `run` compares, and `run --accept REASON` writes it anew and keeps the reason;
//! - [`NUMBERS_REL`]: for each number in the prose beside a command, in README's order, the output it comes from. The number has to be what that
//!   output gives when it is rounded to as many places as README prints.
//!
//! `check` needs no example built: it holds README against the two files.
//!
//! Exits per §69.7: `0` clean; `2` bad usage; `5` unreadable file or example; `8` finding.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Instant;

pub const README_REL: &str = "README.md";
pub const OUTPUTS_REL: &str = "tests/fixtures/readme/outputs.txt";
pub const NUMBERS_REL: &str = "tests/fixtures/readme/numbers.tsv";
/// What every example says about itself, whether it succeeds or refuses.
pub const LANE: &str = "lane=synthetic gate_eligible=false";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub file: &'static str,
    pub line: usize,
    pub text: String,
}

fn finding(file: &'static str, line: usize, text: impl Into<String>) -> Finding {
    Finding {
        file,
        line,
        text: text.into(),
    }
}

/// One example command of README. Its name is the example and its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    pub line: usize,
    pub package: String,
    pub example: String,
    pub args: Vec<String>,
    pub stdin: String,
}

impl Example {
    pub fn name(&self) -> String {
        [std::slice::from_ref(&self.example), &self.args]
            .concat()
            .join(" ")
    }
}

/// A part of README under one heading, if it shows an example.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Section {
    pub line: usize,
    pub title: String,
    pub examples: Vec<Example>,
    /// The numbers of its prose and tables, with their lines.
    pub numbers: Vec<(usize, String)>,
}

/// `cargo run … -p PACKAGE --example NAME [-- ARGS] [<<'END']`, with whatever stands before it.
fn command(line: usize, text: &str) -> Result<Option<(Example, Option<String>)>, Finding> {
    let Some((_, rest)) = text.split_once("cargo run ") else {
        return Ok(None);
    };
    if !rest.contains("--example") {
        return Ok(None);
    }
    let bad = || {
        finding(
            README_REL,
            line,
            format!("cannot read this example command: {text}"),
        )
    };
    let (options, args) = rest.split_once(" -- ").unwrap_or((rest, ""));
    let after = |flag: &str| {
        let mut words = options.split_whitespace();
        words.find(|word| *word == flag)?;
        words.next().map(str::to_owned)
    };
    let (args, end) = match args.split_once("<<") {
        Some((args, end)) => (args, Some(end.trim().trim_matches('\'').to_owned())),
        None => (args, None),
    };
    if args.contains(['\'', '"', '\\', '#', '|', '>', '$']) {
        return Err(bad());
    }
    let example = Example {
        line,
        package: after("-p").ok_or_else(bad)?,
        example: after("--example").ok_or_else(bad)?,
        args: args.split_whitespace().map(str::to_owned).collect(),
        stdin: String::new(),
    };
    Ok(Some((example, end)))
}

/// The sections of README that show an example command.
pub fn read_readme(text: &str) -> Result<Vec<Section>, Finding> {
    let mut sections = vec![Section::default()];
    let mut lines = text.lines().enumerate().map(|(at, line)| (at + 1, line));
    let mut code = false;
    while let Some((at, line)) = lines.next() {
        let section = sections.last_mut().expect("there is always one");
        if line.trim_start().starts_with("```") {
            code = !code;
        } else if code {
            let Some((mut example, end)) = command(at, line)? else {
                continue;
            };
            if let Some(end) = end {
                loop {
                    match lines.next() {
                        Some((_, line)) if line == end => break,
                        Some((_, line)) => example.stdin += &format!("{line}\n"),
                        None => {
                            return Err(finding(
                                README_REL,
                                at,
                                format!("no line {end} ends this input"),
                            ));
                        }
                    }
                }
            }
            section.examples.push(example);
        } else if line.starts_with('#') {
            let title = line.trim_start_matches('#').trim().to_owned();
            sections.push(Section {
                line: at,
                title,
                ..Section::default()
            });
        } else {
            section
                .numbers
                .extend(numbers(&prose(line)).into_iter().map(|number| (at, number)));
        }
    }
    sections.retain(|section| !section.examples.is_empty());
    Ok(sections)
}

/// A line without its code spans and without the targets of its links.
fn prose(line: &str) -> String {
    let mut out = String::new();
    for (at, part) in line.split('`').enumerate() {
        out += if at % 2 == 0 { part } else { "_" };
    }
    while let Some(start) = out.find("](") {
        let Some(length) = out[start..].find(')') else {
            break;
        };
        out.replace_range(start..=start + length, "]");
    }
    out
}

/// Every number in the text: `1.6`, `-2`, `3,111,100` and `85/2`, but not the digits of a name such as H2S or TK-3.
pub fn numbers(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let digit = |at: usize| chars.get(at).is_some_and(char::is_ascii_digit);
    let run = |mut at: usize| {
        while digit(at) {
            at += 1;
        }
        at
    };
    let (mut found, mut at) = (Vec::new(), 0);
    while at < chars.len() {
        if !digit(at) {
            at += 1;
            continue;
        }
        let word = |at: usize| chars[at].is_alphanumeric() || matches!(chars[at], '_' | '.');
        let signed = at > 0 && matches!(chars[at - 1], '-' | '−') && !(at > 1 && word(at - 2));
        let named = at > 0
            && (word(at - 1)
                || !signed && matches!(chars[at - 1], '-' | '−') && chars[at - 2].is_alphabetic());
        let mut end = run(at);
        while chars.get(end) == Some(&',') && run(end + 1) == end + 4 {
            end += 4;
        }
        if matches!(chars.get(end), Some('.' | '/')) && digit(end + 1) {
            end = run(end + 1);
        }
        if !named
            && !chars
                .get(end)
                .is_some_and(|next| next.is_alphanumeric() || *next == '_')
        {
            let sign = if signed { "-" } else { "" };
            found.push(format!(
                "{sign}{}",
                chars[at..end].iter().collect::<String>()
            ));
        }
        at = end;
    }
    found
}

fn value(number: &str) -> Option<f64> {
    let number = number.replace(',', "");
    match number.split_once('/') {
        Some((over, under)) => Some(over.parse::<f64>().ok()? / under.parse::<f64>().ok()?),
        None => number.parse().ok(),
    }
}

/// The number at the end of this text. A minus counts only if no word stands before it: `=-2`, but not `REF-111`.
fn last_number(text: &str) -> Option<f64> {
    let before = text.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '/'));
    let number = value(&text[before.len()..])?;
    let minus = before
        .strip_suffix('-')
        .is_some_and(|word| !word.ends_with(char::is_alphanumeric));
    Some(if minus { -number } else { number })
}

/// What one command printed and how it ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub exit: i32,
    pub stdin: String,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    /// The registered code of its refusal, as the examples print it: `refusal Some(111)` or `FORL-REF-111`.
    pub fn refusal(&self) -> Option<u16> {
        ["refusal Some(", "FORL-REF-"].iter().find_map(|mark| {
            let (_, rest) = self.stderr.split_once(mark)?;
            rest.split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
    }

    pub fn digest(&self) -> String {
        let ending = format!(
            "exit {}\nstdout {}\n{}{}",
            self.exit,
            self.stdout.len(),
            self.stdout,
            self.stderr
        );
        blake3::hash(ending.as_bytes()).to_hex().to_string()
    }

    /// Does this fragment stand on its own in the command, its input or its output, not within a longer word or number?
    fn says(&self, name: &str, fragment: &str) -> bool {
        let part = |c: char| c.is_alphanumeric() || c == '_';
        [name, &self.stdin, &self.stdout, &self.stderr]
            .iter()
            .any(|text| {
                text.match_indices(fragment).any(|(at, _)| {
                    let mut after = text[at + fragment.len()..].chars();
                    let next = after.next();
                    let decimal =
                        next == Some('.') && after.next().is_some_and(|c| c.is_ascii_digit());
                    !text[..at].ends_with(|c: char| part(c) || matches!(c, '.' | '-'))
                        && !next.is_some_and(part)
                        && !decimal
                })
            })
    }
}

/// The recorded outputs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The architecture that wrote them.
    pub arch: String,
    /// Why they were written anew, each time.
    pub reasons: Vec<String>,
    pub of: BTreeMap<String, Output>,
}

const TITLE: &str = "# What README's example commands print. `xtask readme-examples run --accept REASON` writes this file.";

pub fn read_outputs(text: &str) -> Result<Outputs, Finding> {
    let mut outputs = Outputs::default();
    let mut current: Option<&mut Output> = None;
    for (at, line) in text.lines().enumerate() {
        let bad = || {
            finding(
                OUTPUTS_REL,
                at + 1,
                format!("cannot read this line: {line}"),
            )
        };
        let (mark, rest) = line.split_once(' ').unwrap_or((line, ""));
        match (mark, &mut current) {
            ("#", None) if line == TITLE => {}
            ("arch", None) => outputs.arch = rest.to_owned(),
            ("accepted", None) => outputs.reasons.push(rest.to_owned()),
            ("$", _) => {
                let fresh = !outputs.of.contains_key(rest);
                current = fresh.then(|| outputs.of.entry(rest.to_owned()).or_default());
                current.as_ref().ok_or_else(bad)?;
            }
            ("exit", Some(output)) => output.exit = rest.parse().map_err(|_| bad())?,
            ("<", Some(output)) => output.stdin += &format!("{rest}\n"),
            (">", Some(output)) => output.stdout += &format!("{rest}\n"),
            ("!", Some(output)) => output.stderr += &format!("{rest}\n"),
            _ => return Err(bad()),
        }
    }
    Ok(outputs)
}

/// The commands in README's order.
pub fn write_outputs(outputs: &Outputs, sections: &[Section]) -> String {
    let mut out = format!("{TITLE}\narch {}\n", outputs.arch);
    outputs
        .reasons
        .iter()
        .for_each(|reason| out += &format!("accepted {reason}\n"));
    let mut done = BTreeSet::new();
    for example in sections.iter().flat_map(|section| &section.examples) {
        let name = example.name();
        let Some(output) = outputs.of.get(&name).filter(|_| done.insert(name.clone())) else {
            continue;
        };
        out += &format!("$ {name}\nexit {}\n", output.exit);
        for (mark, text) in [
            ('<', &output.stdin),
            ('>', &output.stdout),
            ('!', &output.stderr),
        ] {
            text.lines()
                .for_each(|line| out += &format!("{mark} {line}\n"));
        }
    }
    out
}

/// Where a number of README comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Not from an output, with the reason: a quantity of the text itself.
    Text(String),
    /// The commands, and what to compute from what they print.
    Output(Vec<String>, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub number: String,
    pub source: Source,
}

/// `## TITLE`, then for each number of that section a line `NUMBER⇥text⇥REASON` or `NUMBER⇥COMMAND[ ; COMMAND]⇥EXPRESSION`.
pub fn read_numbers(text: &str) -> Result<BTreeMap<String, Vec<Row>>, Finding> {
    let mut sections: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    let mut title = None;
    for (at, line) in text.lines().enumerate() {
        let bad = |why: &str| finding(NUMBERS_REL, at + 1, format!("{why}: {line}"));
        if let Some(heading) = line.strip_prefix("## ") {
            if sections.insert(heading.to_owned(), Vec::new()).is_some() {
                return Err(bad("this section stands here twice"));
            }
            title = Some(heading.to_owned());
        } else if !line.is_empty() && !line.starts_with("# ") {
            let title = title.as_ref().ok_or_else(|| bad("no section"))?;
            let [number, from, how] = line.split('\t').collect::<Vec<_>>()[..] else {
                return Err(bad(
                    "a row has a number, `text` or commands, and a reason or an expression",
                ));
            };
            let source = match from {
                "text" => Source::Text(how.to_owned()),
                _ => Source::Output(
                    from.split(" ; ").map(str::to_owned).collect(),
                    how.to_owned(),
                ),
            };
            let row = Row {
                line: at + 1,
                number: number.to_owned(),
                source,
            };
            sections.get_mut(title).expect("inserted above").push(row);
        }
    }
    Ok(sections)
}

/// `[fragment]` of a command, its input or its output, whose value is its last number; numbers, `+ - * /` and parentheses.
struct Expression<'a> {
    rest: &'a str,
    outputs: Vec<(&'a str, &'a Output)>,
    used: BTreeSet<&'a str>,
}

impl<'a> Expression<'a> {
    fn eat(&mut self, mark: char) -> bool {
        let rest = self.rest.trim_start();
        let eaten = rest.strip_prefix(mark);
        self.rest = eaten.unwrap_or(rest);
        eaten.is_some()
    }

    fn sum(&mut self) -> Result<f64, String> {
        let mut sum = self.product()?;
        loop {
            if self.eat('+') {
                sum += self.product()?;
            } else if self.eat('-') {
                sum -= self.product()?;
            } else {
                return Ok(sum);
            }
        }
    }

    fn product(&mut self) -> Result<f64, String> {
        let mut product = self.factor()?;
        loop {
            if self.eat('*') {
                product *= self.factor()?;
            } else if self.eat('/') {
                product /= self.factor()?;
            } else {
                return Ok(product);
            }
        }
    }

    fn factor(&mut self) -> Result<f64, String> {
        if self.eat('(') {
            let sum = self.sum()?;
            return if self.eat(')') {
                Ok(sum)
            } else {
                Err("a parenthesis is not closed".into())
            };
        }
        if self.eat('[') {
            let (fragment, rest) = self.rest.split_once(']').ok_or("a bracket is not closed")?;
            self.rest = rest;
            let speakers = self
                .outputs
                .iter()
                .filter(|(name, output)| output.says(name, fragment));
            let speakers: Vec<_> = speakers.map(|(name, _)| *name).collect();
            if speakers.is_empty() {
                return Err(format!("no output says `{fragment}`"));
            }
            self.used.extend(speakers);
            return last_number(fragment).ok_or(format!("`{fragment}` does not end in a number"));
        }
        let end = self
            .rest
            .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | 'e')))
            .unwrap_or(self.rest.len());
        let (number, rest) = self.rest.split_at(end);
        self.rest = rest;
        value(number).ok_or(format!("a number or a bracket is missing before `{rest}`"))
    }
}

/// The value of an expression over the outputs of these commands, each of which it has to use.
fn evaluate(expression: &str, commands: &[String], outputs: &Outputs) -> Result<f64, String> {
    let outputs = commands
        .iter()
        .map(|name| {
            Ok((
                name.as_str(),
                outputs
                    .of
                    .get(name)
                    .ok_or(format!("no recorded output of `{name}`"))?,
            ))
        })
        .collect::<Result<_, String>>()?;
    let mut reader = Expression {
        rest: expression,
        outputs,
        used: BTreeSet::new(),
    };
    let value = reader.sum()?;
    if !reader.rest.trim().is_empty() {
        return Err(format!("cannot read `{}`", reader.rest));
    }
    match commands
        .iter()
        .find(|name| !reader.used.contains(name.as_str()))
    {
        Some(idle) => Err(format!("it uses nothing of `{idle}`")),
        None => Ok(value),
    }
}

/// Is this what README prints when it rounds to the last place that it shows? The slack is only for the error of the arithmetic: README has
/// numbers of twelve digits.
pub fn rounds_to(value_of: f64, number: &str) -> bool {
    let places = number
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len());
    let half = if number.contains('/') {
        0.0
    } else {
        0.5 * 0.1f64.powi(places as i32)
    };
    value(number).is_some_and(|said| (value_of - said).abs() <= half + 1e-13 * said.abs())
}

/// README against the recorded outputs and the table of its numbers.
pub fn check(
    sections: &[Section],
    outputs: &Outputs,
    rows: &BTreeMap<String, Vec<Row>>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut shown: BTreeMap<String, &Example> = BTreeMap::new();
    for example in sections.iter().flat_map(|section| &section.examples) {
        let name = example.name();
        let mut fail = |text: String| findings.push(finding(README_REL, example.line, text));
        if let Some(first) = shown.insert(name.clone(), example) {
            if (&first.package, &first.stdin) != (&example.package, &example.stdin) {
                fail(format!(
                    "`{name}` is not the command of line {}",
                    first.line
                ));
            }
            continue;
        }
        let Some(output) = outputs.of.get(&name) else {
            fail(format!("`{name}` has no recorded output"));
            continue;
        };
        if output.stdin != example.stdin {
            fail(format!("`{name}` was recorded with other input"));
        }
        if !output.stdout.contains(LANE) && !output.stderr.contains(LANE) {
            fail(format!("`{name}` does not say `{LANE}`"));
        }
        if output.exit != 0 && output.refusal().is_none() {
            fail(format!(
                "`{name}` ends with exit {} and names no refusal code",
                output.exit
            ));
        }
    }
    for name in outputs.of.keys().filter(|name| !shown.contains_key(*name)) {
        findings.push(finding(
            OUTPUTS_REL,
            0,
            format!("README does not show `{name}` any more"),
        ));
    }

    for section in sections {
        let empty = Vec::new();
        let rows = rows.get(&section.title).unwrap_or(&empty);
        // The rows stand in README's order. At the first difference the rest of the section says nothing more.
        let same = section
            .numbers
            .iter()
            .zip(rows)
            .take_while(|((_, number), row)| *number == row.number)
            .count();
        match (section.numbers.get(same), rows.get(same)) {
            (Some((line, number)), row) => {
                let instead = row.map_or(String::new(), |row| {
                    format!("; row {} expects {}", row.line, row.number)
                });
                findings.push(finding(
                    README_REL,
                    *line,
                    format!("{number} has no row in {NUMBERS_REL}{instead}"),
                ));
            }
            (None, Some(row)) => findings.push(finding(
                NUMBERS_REL,
                row.line,
                format!("README does not say {} any more", row.number),
            )),
            (None, None) => {}
        }
        for ((line, number), row) in section.numbers.iter().zip(rows).take(same) {
            let Source::Output(commands, expression) = &row.source else {
                continue;
            };
            let text = match evaluate(expression, commands, outputs) {
                Ok(value) if rounds_to(value, number) => continue,
                Ok(value) => format!("{number} does not agree with {expression} = {value}"),
                Err(why) => format!("{number}: {why} (row {})", row.line),
            };
            findings.push(finding(README_REL, *line, text));
        }
    }
    for title in rows
        .keys()
        .filter(|title| !sections.iter().any(|section| section.title == **title))
    {
        findings.push(finding(
            NUMBERS_REL,
            0,
            format!("README shows no example under `{title}`"),
        ));
    }
    findings
}

/// One column that came out differently. Class C1 is floating-point, off by no more than one in the last place that it prints: equality across
/// architectures is not claimed for it. Whole numbers, digests and words are exact.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub place: String,
    pub was: String,
    pub is: String,
    pub c1: bool,
}

fn columns(line: &str) -> Vec<&str> {
    line.split([' ', ',', '=']).collect()
}

/// A decimal fraction and one in the last place that it prints. Whole numbers are none.
fn fraction(text: &str) -> Option<(f64, f64)> {
    let (mantissa, power) = text.split_once('e').unwrap_or((text, "0"));
    let places = mantissa
        .split_once('.')
        .map_or(0, |(_, places)| places.len()) as i32;
    let written = mantissa.len() < text.len() || places > 0;
    Some((
        text.parse().ok().filter(|_| written)?,
        10f64.powi(power.parse::<i32>().ok()? - places),
    ))
}

fn alike(a: &str, b: &str) -> bool {
    match (fraction(a), fraction(b)) {
        (Some((a, one)), Some((b, other))) => (a - b).abs() <= 1.001 * one.max(other),
        _ => false,
    }
}

/// Where two outputs differ, column by column if they have the same shape.
pub fn differences(was: &Output, is: &Output) -> Vec<Difference> {
    let mut found = Vec::new();
    if was.exit != is.exit {
        found.push(Difference {
            place: "exit".into(),
            was: was.exit.to_string(),
            is: is.exit.to_string(),
            c1: false,
        });
    }
    for (stream, was, is) in [
        ("stdout", &was.stdout, &is.stdout),
        ("stderr", &was.stderr, &is.stderr),
    ] {
        let (old, new): (Vec<_>, Vec<_>) = (was.lines().collect(), is.lines().collect());
        for at in 0..old.len().max(new.len()) {
            let (old, new) = (
                old.get(at).copied().unwrap_or("(no line)"),
                new.get(at).copied().unwrap_or("(no line)"),
            );
            let (a, b) = (columns(old), columns(new));
            let place = |column: String| format!("{stream} line {}{column}", at + 1);
            if a.len() != b.len() {
                found.push(Difference {
                    place: place(String::new()),
                    was: old.into(),
                    is: new.into(),
                    c1: false,
                });
                continue;
            }
            for (column, (a, b)) in a.iter().zip(&b).enumerate().filter(|(_, (a, b))| a != b) {
                let place = place(format!(" column {}", column + 1));
                found.push(Difference {
                    place,
                    was: (*a).into(),
                    is: (*b).into(),
                    c1: alike(a, b),
                });
            }
        }
    }
    found
}

/// Run one built example.
fn perform(folder: &Path, example: &Example) -> Result<Output, String> {
    let failed = |error: std::io::Error| format!("`{}`: {error}", example.name());
    let mut child = Command::new(folder.join(&example.example))
        .args(&example.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    // An example that does not read its input closes the pipe, which is no failure.
    let _ = child
        .stdin
        .take()
        .expect("piped above")
        .write_all(example.stdin.as_bytes());
    let done = child.wait_with_output().map_err(failed)?;
    let text = |bytes: Vec<u8>| match String::from_utf8(bytes) {
        Ok(text) if text.is_empty() || text.ends_with('\n') => Ok(text),
        _ => Err(format!(
            "`{}` prints something else than whole lines of text",
            example.name()
        )),
    };
    let exit = done
        .status
        .code()
        .ok_or(format!("`{}` was ended by a signal", example.name()))?;
    Ok(Output {
        exit,
        stdin: example.stdin.clone(),
        stdout: text(done.stdout)?,
        stderr: text(done.stderr)?,
    })
}

/// Run every example command of README, `jobs` at a time. The seconds stand beside each output.
pub fn perform_all(
    folder: &Path,
    sections: &[Section],
    jobs: usize,
) -> Vec<(Example, f64, Result<Output, String>)> {
    let mut names = BTreeSet::new();
    let examples = sections.iter().flat_map(|section| &section.examples);
    let examples: Vec<_> = examples
        .filter(|example| names.insert(example.name()))
        .collect();
    let (next, (send, receive)) = (AtomicUsize::new(0), mpsc::channel());
    std::thread::scope(|scope| {
        for send in vec![send; jobs.max(1)] {
            let (next, examples) = (&next, &examples);
            scope.spawn(move || {
                while let Some(example) = examples.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let start = Instant::now();
                    let output = perform(folder, example);
                    if send
                        .send(((*example).clone(), start.elapsed().as_secs_f64(), output))
                        .is_err()
                    {
                        break;
                    }
                }
            });
        }
    });
    let mut done: Vec<_> = receive.into_iter().collect();
    done.sort_by_key(|(example, ..)| example.line);
    done
}
