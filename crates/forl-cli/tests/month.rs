//! What `forl month` answers, as a program (RC-64).

/// Asked of the library, because the program may have been built again since, with the month.
#[cfg(not(feature = "month"))]
#[test]
fn a_build_without_the_month_says_how_to_get_it() {
    let forl_cli::Answer { out, err, exit } = forl_cli::run(&["month".to_owned()]);
    assert_eq!((exit, out.as_str()), (4, ""));
    assert!(err.starts_with("forl: this build has no month\n"), "{err}");
    assert!(err.contains("--features refinery,month"), "{err}");
}

#[cfg(feature = "month")]
mod month {
    use forl_types::JsonValue;
    use std::io::Write;
    use std::process::{Command, Stdio};

    /// The program with these words, and what it said to a player who says `says`.
    fn told(words: &[&str], says: &str) -> (Option<i32>, String, String) {
        let mut program = Command::new(env!("CARGO_BIN_EXE_forl"))
            .args(words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("it starts");
        let mut hears = program.stdin.take().expect("a pipe");
        // It may have ended before it was told anything.
        let _ = hears.write_all(says.as_bytes());
        drop(hears);
        let end = program.wait_with_output().expect("it ends");
        let text = |bytes| String::from_utf8(bytes).expect("text");
        (end.status.code(), text(end.stdout), text(end.stderr))
    }

    fn json(text: &str) -> JsonValue {
        JsonValue::parse(text).unwrap_or_else(|error| panic!("{error}: {text}"))
    }

    fn member<'a>(value: &'a JsonValue, name: &str) -> &'a JsonValue {
        value
            .get(name)
            .unwrap_or_else(|| panic!("no {name} in {value:?}"))
    }

    /// What every call says first, on standard error.
    const INVENTED: &str = "The refinery is invented, and so are its ships";

    #[test]
    fn the_rules_name_the_command_that_was_typed() {
        for words in [
            &["month", "help"][..],
            &["month", "help", "enter"],
            &["month", "sealed", "help", "enter"],
        ] {
            let (code, out, err) = told(words, "");
            assert_eq!(
                (code, err.lines().count()),
                (Some(0), 1),
                "{words:?}: {err}"
            );
            assert!(err.starts_with(INVENTED), "{err}");
            assert!(!out.contains("refinery_month"), "{words:?}: {out}");
            // What a program is sent has no command in it.
            assert_eq!(
                out.contains("forl month play"),
                words.len() == 2,
                "{words:?}: {out}"
            );
        }
    }

    #[test]
    fn wrong_words_exit_2_and_print_nothing_to_whoever_reads_results() {
        for (words, why) in [
            (&["month", "--hours"][..], "--hours needs a word behind it"),
            (&["month", "play", "1", "0"], "a month has at least one day"),
            (&["month", "sing"], "there is no `sing`"),
        ] {
            let (code, out, err) = told(words, "");
            assert_eq!((code, out.as_str()), (Some(2), ""), "{words:?}: {err}");
            assert!(err.starts_with(INVENTED), "{err}");
            assert!(
                err.ends_with(&format!("\nforl: {why}\ntry: forl month help\n")),
                "{err}"
            );
        }
    }

    /// Three mornings on which nobody does anything. The refinery runs on, and the last line but one says what that earned.
    #[test]
    fn a_month_is_played_over_standard_input_and_output() {
        let words = ["month", "play", "1", "3", "alone"];
        let (code, out, err) = told(&words, "done\ndone\ndone\n");
        assert_eq!(code, Some(0), "{err}");
        assert!(err.contains("sell diesel 2400"), "the rules: {err}");
        let lines: Vec<_> = out.lines().map(json).collect();
        let [.., end, lane] = &lines[..] else {
            panic!("{out}");
        };
        assert_eq!(member(end, "manager"), &JsonValue::String("you".into()));
        assert_eq!(member(end, "hours"), &JsonValue::Number("72".into()));
        assert_eq!(member(lane, "gate_eligible"), &JsonValue::Bool(false));
        assert_eq!(told(&words, "done\ndone\ndone\n").1, out);
    }

    /// The same three mornings as tables. A pipe gets them only if it asks, and both ways tell the same dollars.
    #[test]
    fn a_person_gets_tables_and_a_program_never_unasked() {
        let moves = "sell coke 100\ndone\n";
        let play = ["play", "1", "3", "alone"];
        let said = |look: &[&str]| told(&[&["month"][..], look, &play[..]].concat(), moves);
        let (code, page, err) = said(&["--table"]);
        assert_eq!((code, err.lines().count()), (Some(0), 1), "{err}");
        for part in [
            "You run this refinery.",
            "Day 0, the last is 2.",
            "tons in the tank",
            "100 t of coke go out today",
            "All of it is invented.",
        ] {
            assert!(page.contains(part), "{part}: {page}");
        }
        // Nobody types, so nobody is asked.
        assert!(!page.contains('{') && !page.contains("\n> "), "{page}");
        let (_, lines, _) = said(&[]);
        assert_eq!(said(&["--json"]).1, lines);
        let ends: Vec<_> = lines.lines().map(json).collect();
        let JsonValue::Number(earned) = member(&ends[ends.len() - 2], "earned_usd") else {
            panic!("{lines}");
        };
        let row = page.lines().find(|line| line.starts_with("  you "));
        let shown = row
            .and_then(|row| row.split_whitespace().nth(1))
            .expect("a row");
        assert_eq!(shown.replace(',', ""), *earned);
        let (code, out, err) = told(&["month", "--table", "help"], "");
        assert_eq!((code, out.as_str()), (Some(2), ""), "{err}");
        assert!(
            err.ends_with("forl: only `play` has tables\ntry: forl month --table play\n"),
            "{err}"
        );
    }

    /// `forl month help | head -1` is no mistake.
    #[test]
    fn whoever_reads_may_stop_early() {
        let mut program = Command::new(env!("CARGO_BIN_EXE_forl"))
            .args(["month", "help"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("it starts");
        drop(program.stdout.take());
        let end = program.wait_with_output().expect("it ends");
        let err = String::from_utf8(end.stderr).expect("text");
        assert_eq!(
            (end.status.code(), err.lines().count()),
            (Some(0), 1),
            "{err}"
        );
    }
}
