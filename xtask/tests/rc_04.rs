//! RC-04: README's example commands, their recorded outputs and the numbers that README takes from them.
//!
//! These tests run no example. `scripts/e2e/rc_04_readme_examples.sh` builds and runs them all.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use xtask::readme_examples::{
    Difference, Finding, LANE, NUMBERS_REL, OUTPUTS_REL, Output, Outputs, README_REL, Row, Section,
    Source, check, differences, numbers, read_numbers, read_outputs, read_readme, rounds_to,
    write_outputs,
};

struct Held {
    readme: String,
    sections: Vec<Section>,
    outputs: Outputs,
    rows: BTreeMap<String, Vec<Row>>,
}

fn held(readme: &str, outputs: &str, rows: &str) -> Held {
    Held {
        readme: readme.to_owned(),
        sections: read_readme(readme).unwrap(),
        outputs: read_outputs(outputs).unwrap(),
        rows: read_numbers(rows).unwrap(),
    }
}

impl Held {
    fn findings(&self) -> Vec<Finding> {
        check(&self.sections, &self.outputs, &self.rows)
    }

    /// The findings for another README.
    fn with_readme(&self, readme: &str) -> Vec<Finding> {
        check(&read_readme(readme).unwrap(), &self.outputs, &self.rows)
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// README and the two files as they stand in this repository.
fn live() -> Held {
    let read = |path: &str| std::fs::read_to_string(repo().join(path)).unwrap();
    held(&read(README_REL), &read(OUTPUTS_REL), &read(NUMBERS_REL))
}

const README: &str = "# A project of 12 parts

## Make something

It takes 1,234.6 g and 85/2 h for 3.7 mol of H2S at -2 °C, see `x 9` and [the 1st note](a/7.md).

```sh
cargo run --locked -p forl-x --example make -- 5 a
RUST_LOG=off cargo run -p forl-x --example feed -- 1 <<'END'
rate 40
END
cargo test -p forl-x
```

It is fed at 40.

## Nothing to run

There are 99 of them.
";

fn outputs() -> String {
    format!(
        "arch x86_64
$ make 5 a
exit 0
> {LANE}
> mass_fg=1234560000000000000 half=85/2
> row,3500000000,200000000
> low=-2
$ feed 1
exit 3
< rate 40
! {LANE}
! refusal Some(111)
"
    )
}

const NUMBERS: &str = "# Where they come from.

## Make something
1,234.6\tmake 5 a\t[mass_fg=1234560000000000000]/1e15
85/2\tmake 5 a\t[half=85/2]
3.7\tmake 5 a\t([row,3500000000]+[row,3500000000,200000000])/1e9
-2\tmake 5 a\t[low=-2]
40\tfeed 1\t[rate 40]
";

fn small() -> Held {
    held(README, &outputs(), NUMBERS)
}

/// The one finding, as `file:line: text`.
fn only(findings: &[Finding]) -> String {
    let [one] = findings else {
        panic!("one finding expected: {findings:#?}")
    };
    format!("{}:{}: {}", one.file, one.line, one.text)
}

#[test]
fn readme_is_read_with_its_commands_inputs_and_numbers() {
    let small = small();
    let [section] = &small.sections[..] else {
        panic!("a section without an example does not count")
    };
    assert_eq!((section.line, &section.title[..]), (3, "Make something"));
    let [make, feed] = &section.examples[..] else {
        panic!("two examples expected: {:#?}", section.examples)
    };
    assert_eq!((make.line, make.name()), (8, "make 5 a".to_owned()));
    assert_eq!((&make.package[..], &make.stdin[..]), ("forl-x", ""));
    assert_eq!((feed.line, feed.name()), (9, "feed 1".to_owned()));
    assert_eq!(feed.stdin, "rate 40\n");
    let of_line = |line| {
        let all = section.numbers.iter().filter(move |(at, _)| *at == line);
        all.map(|(_, number)| &number[..]).collect::<Vec<_>>()
    };
    assert_eq!(of_line(5), ["1,234.6", "85/2", "3.7", "-2"]);
    assert_eq!(of_line(15), ["40"]);
    assert_eq!(small.findings(), []);
}

#[test]
fn a_command_that_cannot_be_read_is_an_error() {
    for (command, why) in [
        (
            "cargo run -p forl-x --example make -- \"a b\"",
            "cannot read",
        ),
        ("cargo run --example make", "cannot read"),
        (
            "cargo run -p forl-x --example make -- 1 | head",
            "cannot read",
        ),
        (
            "cargo run -p forl-x --example make -- <<'END'",
            "no line END",
        ),
    ] {
        let error = read_readme(&format!("## A\n```sh\n{command}\n")).unwrap_err();
        assert_eq!((error.file, error.line), (README_REL, 3));
        assert!(error.text.contains(why), "{command}: {}", error.text);
    }
}

#[test]
fn a_number_is_told_from_a_name() {
    for (text, expected) in [
        ("3,111,100 J, then 1.65.", &["3,111,100", "1.65"][..]),
        ("steps 1,2 and 3", &["1", "2", "3"]),
        ("85/2 of 5-10 at -2 or −3", &["85/2", "5", "10", "-2", "-3"]),
        ("H2S, TK-3, BD-140, v2, x86_64, 2x", &[]),
    ] {
        assert_eq!(numbers(text), expected, "{text}");
    }
}

#[test]
fn a_number_agrees_if_the_output_rounds_to_it() {
    for (value, number) in [
        (1.65, "1.65"),
        (1.6549, "1.65"),
        (1.645_1, "1.65"),
        (3_111_100.0, "3,111,100"),
        (42.5, "85/2"),
        (-2.0, "-2"),
        (0.004, "0.00"),
    ] {
        assert!(rounds_to(value, number), "{value} is {number}");
    }
    for (value, number) in [
        (1.656, "1.65"),
        (1.644, "1.65"),
        (3_111_101.0, "3,111,100"),
        (42.501, "85/2"),
        // Twelve digits: the slack for the arithmetic must not hide the last one.
        (34.855373514142, "34.855373515"),
        (2.0, "-2"),
        (0.006, "0.00"),
        (f64::NAN, "1"),
        (1.0, "one"),
    ] {
        assert!(!rounds_to(value, number), "{value} is not {number}");
    }
}

#[test]
fn an_expression_uses_what_the_commands_say_and_nothing_else() {
    for (from, how, why) in [
        ("make 5 a", "[mass_fg=1234560000000000000]", "agree"),
        ("make 5 a", "1234.6", "uses nothing of `make 5 a`"),
        (
            "make 5 a ; feed 1",
            "[half=85/2]",
            "uses nothing of `feed 1`",
        ),
        ("make 6", "[half=85/2]", "no recorded output of `make 6`"),
        // Only whole numbers and words count: a digit left out is not said.
        ("make 5 a", "[mass_fg=123456]", "no output says"),
        ("make 5 a", "[fg=1234560000000000000]", "no output says"),
        ("make 5 a", "[half=85]/[half=85/2]*[row]", "end in a number"),
        ("make 5 a", "([low=-2]", "parenthesis"),
        ("make 5 a", "[low=-2", "bracket"),
        ("make 5 a", "[low=-2] 3", "cannot read"),
        ("make 5 a", "-[low=-2]", "missing"),
    ] {
        let row = "1,234.6\tmake 5 a\t[mass_fg=1234560000000000000]/1e15";
        let rows = NUMBERS.replace(row, &format!("1,234.6\t{from}\t{how}"));
        let finding = only(&held(README, &outputs(), &rows).findings());
        assert!(finding.starts_with("README.md:5: 1,234.6"), "{finding}");
        assert!(finding.contains(why), "{how}: {finding}");
    }
}

#[test]
fn a_command_needs_a_recorded_output_with_its_lane_and_its_refusal() {
    let small = small();
    let more = README.replace(
        "cargo test -p forl-x\n",
        "cargo run -p forl-x --example make -- 6\n",
    );
    assert_eq!(
        only(&small.with_readme(&more)),
        "README.md:12: `make 6` has no recorded output"
    );
    let other = README.replace("rate 40\n", "rate 40 \n");
    assert_eq!(
        only(&small.with_readme(&other)),
        "README.md:9: `feed 1` was recorded with other input"
    );
    let package = README.replace(
        "cargo test -p forl-x\n",
        "cargo run -p forl-y --example make -- 5 a\n",
    );
    assert_eq!(
        only(&small.with_readme(&package)),
        "README.md:12: `make 5 a` is not the command of line 8"
    );
    let again = README.replace(
        "cargo test -p forl-x\n",
        "cargo run -p forl-x --example make -- 5 a\n",
    );
    assert_eq!(small.with_readme(&again), []);

    for (old, new, expected) in [
        (
            format!("> {LANE}\n"),
            String::new(),
            format!("README.md:8: `make 5 a` does not say `{LANE}`"),
        ),
        (
            "! refusal Some(111)\n".into(),
            "! it failed\n".into(),
            "README.md:9: `feed 1` ends with exit 3 and names no refusal code".into(),
        ),
        (
            "$ feed 1\n".into(),
            "$ gone 7\nexit 0\n$ feed 1\n".into(),
            format!("{OUTPUTS_REL}:0: README does not show `gone 7` any more"),
        ),
    ] {
        let text = outputs().replace(&old, &new);
        assert_eq!(only(&held(README, &text, NUMBERS).findings()), expected);
    }
}

#[test]
fn a_number_needs_its_row_and_a_row_its_number() {
    let small = small();
    let more = README.replace("It is fed at 40.", "It is fed at 40, 7 times.");
    assert_eq!(
        only(&small.with_readme(&more)),
        format!("README.md:15: 7 has no row in {NUMBERS_REL}")
    );
    let less = README.replace("It is fed at 40.", "It is fed.");
    assert_eq!(
        only(&small.with_readme(&less)),
        format!("{NUMBERS_REL}:8: README does not say 40 any more")
    );
    let renamed = README.replace("## Make something", "## Make it");
    let findings = small.with_readme(&renamed);
    let texts: Vec<_> = findings.iter().map(|one| &one.text[..]).collect();
    assert_eq!(
        texts,
        [
            &format!("1,234.6 has no row in {NUMBERS_REL}")[..],
            "README shows no example under `Make something`"
        ]
    );
}

#[test]
fn the_files_are_read_strictly() {
    for text in ["> before a command\n", "$ a\nexit x\n", "$ a\n$ a\n", "?\n"] {
        assert_eq!(read_outputs(text).unwrap_err().file, OUTPUTS_REL, "{text}");
    }
    for text in [
        "1\ttext\ta\n",
        "## A\n1\ttext\n",
        "## A\n## A\n",
        "## A\nx\n",
    ] {
        assert_eq!(read_numbers(text).unwrap_err().file, NUMBERS_REL, "{text}");
    }
    let small = small();
    let written = write_outputs(&small.outputs, &small.sections);
    assert_eq!(read_outputs(&written).unwrap(), small.outputs);
}

#[test]
fn only_the_last_place_of_a_fraction_may_differ_between_machines() {
    let output = |line: &str| Output {
        stdout: format!("{line}\n"),
        ..Output::default()
    };
    let was = output("mass_fg=1234 share=0.250001,1.5e-9 digest=ab12");
    for (is, c1) in [
        ("mass_fg=1234 share=0.250002,1.5e-9 digest=ab12", true),
        ("mass_fg=1234 share=0.250001,1.6e-9 digest=ab12", true),
        ("mass_fg=1234 share=0.250003,1.5e-9 digest=ab12", false),
        ("mass_fg=1235 share=0.250001,1.5e-9 digest=ab12", false),
        ("mass_fg=1234 share=0.250001,1.5e-9 digest=ab13", false),
        ("mass_fg=1234 share=0.250001,1.5e-9", false),
    ] {
        let found = differences(&was, &output(is));
        assert_eq!(found.len(), 1, "{is}: {found:?}");
        assert_eq!(found[0].c1, c1, "{is}: {found:?}");
    }
    assert_eq!(differences(&was, &was), []);
    let refused = Output {
        exit: 1,
        ..was.clone()
    };
    let exit = Difference {
        place: "exit".into(),
        was: "0".into(),
        is: "1".into(),
        c1: false,
    };
    assert_eq!(differences(&was, &refused), [exit]);
}

/// The commands of README that show a refusal: how each ends, and with which registered code.
const REFUSALS: [(&str, i32, u16); 16] = [
    ("fcc_regenerator air-shortage", 1, 111),
    ("fcc_regenerator strict-heat", 1, 103),
    ("coker_campaign 72 1000 300", 3, 111),
    ("coker_campaign 72 2000 191", 3, 111),
    ("scheduled_dispatch hold", 1, 111),
    ("plant_dispatch 1100 600 30000000", 1, 111),
    ("plant_dispatch 2000 1 30000000", 1, 111),
    ("plant_dispatch 2000 600 10000000", 1, 105),
    ("l0_conversion naphtha 0 1750000 300000", 1, 105),
    ("l0_conversion naphtha 0 2500000 225124", 1, 111),
    ("tank_dispatch 1 5000", 1, 111),
    ("tank_dispatch 20000 1", 1, 111),
    ("water_treatment 90 0 331000", 1, 111),
    (
        "hydrogen_dispatch 1000000 1000000 3000000 A 80 1600000",
        1,
        111,
    ),
    ("reformer_hydrogen 100 2000000 3", 1, 110),
    ("reformer_hydrogen 100 1177150 2", 1, 111),
];

#[test]
fn readme_agrees_with_the_recorded_outputs() {
    let live = live();
    assert_eq!(live.findings(), []);
    let examples = live.sections.iter().flat_map(|section| &section.examples);
    let mut refused: Vec<_> = examples
        .filter_map(|example| {
            let output = &live.outputs.of[&example.name()];
            (output.exit != 0).then(|| (example.name(), output.exit, output.refusal().unwrap()))
        })
        .collect();
    refused.sort();
    refused.dedup(); // README may show a command twice.
    let mut expected = REFUSALS.map(|(name, exit, code)| (name.to_owned(), exit, code));
    expected.sort();
    assert_eq!(refused, expected);
}

/// Change each digit of each number in README's prose, one at a time: the check has to name that line.
#[test]
fn a_wrong_digit_in_readme_is_found_at_its_line() {
    let live = live();
    let lines: Vec<&str> = live.readme.lines().collect();
    let digits = |line: &str| line.chars().filter(char::is_ascii_digit).count();
    let mut changed = 0;
    for section in &live.sections {
        for (line, number) in &section.numbers {
            // Every place in the line where this number stands.
            let text = lines[line - 1];
            for (at, _) in text.match_indices(&number[..]) {
                for (place, digit) in number.char_indices().filter(|(_, c)| c.is_ascii_digit()) {
                    let other = char::from(b'0' + (digit as u8 - b'0' + 1) % 10);
                    let mut wrong = text.to_owned();
                    wrong.replace_range(at + place..=at + place, &other.to_string());
                    let mut readme = lines.clone();
                    readme[line - 1] = &wrong;
                    let readme = readme.join("\n");
                    if read_readme(&readme).unwrap() == live.sections {
                        // Not this number: the digits of a name, of code or of a link.
                        continue;
                    }
                    let findings = live.with_readme(&readme);
                    assert!(
                        findings
                            .iter()
                            .any(|one| (one.file, one.line) == (README_REL, *line)),
                        "{line}: {text} -> {wrong}: {findings:#?}"
                    );
                    changed += 1;
                }
            }
        }
    }
    let all = live.sections.iter().flat_map(|section| &section.numbers);
    let all: usize = all.map(|(_, number)| digits(number)).sum();
    assert!(changed >= all, "{changed} of {all} digits changed");
}

/// The same with the table changed along with README. Now only the output itself can tell, and it does for each number that has one.
#[test]
fn a_wrong_digit_in_readme_and_in_the_table_is_found_too() {
    let live = live();
    let (mut changed, mut missed) = (0, Vec::new());
    for section in &live.sections {
        for (place, (line, right)) in section.numbers.iter().enumerate() {
            if matches!(live.rows[&section.title][place].source, Source::Text(_)) {
                continue;
            }
            for (at, digit) in right.char_indices().filter(|(_, c)| c.is_ascii_digit()) {
                let mut wrong = right.clone();
                let other = char::from(b'0' + (digit as u8 - b'0' + 1) % 10);
                wrong.replace_range(at..=at, &other.to_string());
                // The section alone, with this number wrong on both sides.
                let mut section = section.clone();
                section.numbers[place].1 = wrong.clone();
                let mut rows = live.rows[&section.title].clone();
                rows[place].number = wrong.clone();
                let rows = BTreeMap::from([(section.title.clone(), rows)]);
                let findings = check(&[section], &live.outputs, &rows);
                let expected = format!("{wrong} does not agree with ");
                changed += 1;
                if !findings.iter().any(|one| {
                    (one.file, one.line) == (README_REL, *line) && one.text.starts_with(&expected)
                }) {
                    missed.push(format!("line {line}: {right} -> {wrong}"));
                }
            }
        }
    }
    assert_eq!(missed, [""; 0]);
    assert!(changed > 500, "only {changed} digits changed");
}

/// The command itself, on a small project whose examples are shell scripts.
#[cfg(unix)]
#[test]
fn the_command_records_compares_and_refuses() {
    use std::os::unix::fs::PermissionsExt;

    let root =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("rc_04-{}", std::process::id()));
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    };
    let script = |name: &str, body: &str| {
        let path = write(&format!("built/{name}"), &format!("#!/bin/sh\n{body}\n"));
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    let make = |mass: &str| {
        let rows = "echo row,3500000000,200000000; echo low=-2";
        script(
            "make",
            &format!("echo {LANE}; echo mass_fg={mass} half=85/2; {rows}"),
        );
    };
    let xtask = |args: &[&str]| {
        let done = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("readme-examples")
            .args(args)
            .args(["--root", root.to_str().unwrap()])
            .output()
            .unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (
            done.status.code().unwrap(),
            text(done.stdout),
            text(done.stderr),
        )
    };
    let built = root.join("built");
    let run =
        |more: &[&str]| xtask(&[&["run", "--folder", built.to_str().unwrap()], more].concat());

    write(README_REL, README);
    write(NUMBERS_REL, NUMBERS);
    make("1234560000000000000");
    script(
        "feed",
        &format!("read line; echo \"{LANE} $line\" >&2; echo 'refusal Some(111)' >&2; exit 3"),
    );

    // Nothing is recorded yet, and only a reason records it.
    assert_eq!(xtask(&["check"]).0, 5);
    assert_eq!(run(&[]).0, 5);
    let (exit, table, _) = run(&["--accept", "the first time"]);
    assert_eq!(exit, 0, "{table}");
    let recorded = std::fs::read_to_string(root.join(OUTPUTS_REL)).unwrap();
    let accepted = format!(
        "accepted 2 of 2 on {}: the first time\n",
        std::env::consts::ARCH
    );
    assert!(recorded.contains(&accepted), "{recorded}");
    assert!(
        recorded.contains(&format!("! {LANE} rate 40\n")),
        "{recorded}"
    );
    assert_eq!(xtask(&["check"]).0, 0);
    let (exit, table, _) = run(&["--jobs", "2"]);
    assert_eq!(exit, 0);
    assert!(table.contains("9\tfeed 1\t3\t111\t"), "{table}");

    // One gram more: the run says where, and records nothing on its own.
    make("1235560000000000000");
    let (exit, table, errors) = run(&[]);
    assert_eq!(exit, 8, "{table}");
    let place =
        "make 5 a: stdout line 2 column 2 was 1234560000000000000, is 1235560000000000000 (exact)";
    assert!(errors.contains(place), "{errors}");
    let now = std::fs::read_to_string(root.join(OUTPUTS_REL)).unwrap();
    assert_eq!(now, recorded);

    // Accepted, it stands there with its reason, and README is what is wrong now.
    let (exit, _, errors) = run(&["--accept", "a heavier product"]);
    assert_eq!(exit, 8);
    assert!(errors.contains("README.md:5: 1,234.6"), "{errors}");
    let now = std::fs::read_to_string(root.join(OUTPUTS_REL)).unwrap();
    assert!(
        now.contains(": the first time\naccepted 1 of 2 on "),
        "{now}"
    );

    // An example that is not built is no finding, but the run cannot be done.
    std::fs::rename(built.join("feed"), built.join("fed")).unwrap();
    assert_eq!(run(&[]).0, 5);
    assert_eq!(xtask(&["run"]).0, 2);
    assert_eq!(xtask(&["write"]).0, 2);
}
