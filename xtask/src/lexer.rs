//! A small Rust lexer: enough to find attributes and the `unsafe` keyword outside comments and literals.
//!
//! It recognises line and nested block comments, string, byte-string, C-string and raw-string literals, char and
//! byte literals, lifetimes, raw identifiers, numbers and punctuation, and it checks that `()`, `[]` and `{}` balance.
//! An unterminated comment or literal, or an unbalanced delimiter, makes the file unparseable (exit 2 in the lint).

/// One token kind. Literals and lifetimes carry no text: the lint never looks inside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Punct(char),
    Lit,
}

/// A token and the 1-based line it starts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
}

/// Why a file could not be lexed, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub line: usize,
    pub what: String,
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn err(line: usize, what: &str) -> LexError {
    LexError {
        line,
        what: what.to_string(),
    }
}

/// Scan a quoted string body starting just after the opening `"`. Returns the index after the closing quote.
fn scan_string(
    chars: &[char],
    mut k: usize,
    line: &mut usize,
    start: usize,
) -> Result<usize, LexError> {
    while k < chars.len() {
        match chars[k] {
            '\\' => {
                if k + 1 < chars.len() && chars[k + 1] == '\n' {
                    *line += 1;
                }
                k += 2;
            }
            '"' => return Ok(k + 1),
            '\n' => {
                *line += 1;
                k += 1;
            }
            _ => k += 1,
        }
    }
    Err(err(start, "unterminated string literal"))
}

/// Scan a raw string starting at the first `#` or `"` after the `r` prefix. Returns the index after its end.
fn scan_raw(
    chars: &[char],
    mut k: usize,
    line: &mut usize,
    start: usize,
) -> Option<Result<usize, LexError>> {
    let mut hashes = 0usize;
    while k < chars.len() && chars[k] == '#' {
        hashes += 1;
        k += 1;
    }
    if k >= chars.len() || chars[k] != '"' {
        return None;
    }
    k += 1;
    while k < chars.len() {
        if chars[k] == '\n' {
            *line += 1;
        }
        if chars[k] == '"' {
            let mut h = 0usize;
            let mut m = k + 1;
            while h < hashes && m < chars.len() && chars[m] == '#' {
                h += 1;
                m += 1;
            }
            if h == hashes {
                return Some(Ok(m));
            }
        }
        k += 1;
    }
    Some(Err(err(start, "unterminated raw string literal")))
}

/// Scan a char or byte literal starting at the opening `'`. Returns the index after the closing quote, or `None`
/// when the quote starts a lifetime or label instead.
fn scan_char(chars: &[char], k: usize, start: usize) -> Option<Result<usize, LexError>> {
    let n = chars.len();
    if k + 1 < n && chars[k + 1] == '\\' {
        let mut m = k + 3;
        while m < n && m < k + 16 {
            if chars[m] == '\'' {
                return Some(Ok(m + 1));
            }
            if chars[m] == '\n' {
                break;
            }
            m += 1;
        }
        return Some(Err(err(start, "unterminated char literal")));
    }
    if k + 2 < n && chars[k + 2] == '\'' {
        return Some(Ok(k + 3));
    }
    None
}

/// Lex `src` into tokens. A leading shebang line (`#!` not followed by `[`) is skipped.
pub fn lex(src: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut out = Vec::new();
    let mut stack: Vec<(char, usize)> = Vec::new();

    if n >= 2 && chars[0] == '#' && chars[1] == '!' {
        let mut j = 2;
        while j < n && (chars[j] == ' ' || chars[j] == '\t') {
            j += 1;
        }
        if j >= n || chars[j] != '[' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
        }
    }

    while i < n {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '/' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '*' {
            let start = line;
            let mut depth = 1usize;
            i += 2;
            while i < n && depth > 0 {
                if chars[i] == '\n' {
                    line += 1;
                    i += 1;
                } else if chars[i] == '/' && i + 1 < n && chars[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && i + 1 < n && chars[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            if depth > 0 {
                return Err(err(start, "unterminated block comment"));
            }
            continue;
        }
        let start = line;
        // Prefixed literals: r"..", r#".."#, br"..", cr"..", b"..", c"..", b'..'; and raw identifiers r#ident.
        if c == 'r' || c == 'b' || c == 'c' {
            let raw_at = if c == 'r' {
                Some(i + 1)
            } else if i + 1 < n && chars[i + 1] == 'r' {
                Some(i + 2)
            } else {
                None
            };
            if let Some(k) = raw_at {
                if let Some(res) = scan_raw(&chars, k, &mut line, start) {
                    i = res?;
                    out.push(Token {
                        tok: Tok::Lit,
                        line: start,
                    });
                    continue;
                }
                if c == 'r' && k + 1 < n && chars[k] == '#' && is_ident_start(chars[k + 1]) {
                    let s = k + 1;
                    let mut m = s;
                    while m < n && is_ident_continue(chars[m]) {
                        m += 1;
                    }
                    out.push(Token {
                        tok: Tok::Ident(chars[s..m].iter().collect()),
                        line,
                    });
                    i = m;
                    continue;
                }
            }
            if (c == 'b' || c == 'c') && i + 1 < n && chars[i + 1] == '"' {
                i = scan_string(&chars, i + 2, &mut line, start)?;
                out.push(Token {
                    tok: Tok::Lit,
                    line: start,
                });
                continue;
            }
            if c == 'b'
                && i + 1 < n
                && chars[i + 1] == '\''
                && let Some(res) = scan_char(&chars, i + 1, start)
            {
                i = res?;
                out.push(Token {
                    tok: Tok::Lit,
                    line: start,
                });
                continue;
            }
        }
        if c == '"' {
            i = scan_string(&chars, i + 1, &mut line, start)?;
            out.push(Token {
                tok: Tok::Lit,
                line: start,
            });
            continue;
        }
        if c == '\'' {
            match scan_char(&chars, i, start) {
                Some(res) => {
                    i = res?;
                    out.push(Token {
                        tok: Tok::Lit,
                        line: start,
                    });
                }
                None => {
                    // A lifetime or label: the quote and its identifier.
                    let mut m = i + 1;
                    while m < n && is_ident_continue(chars[m]) {
                        m += 1;
                    }
                    out.push(Token {
                        tok: Tok::Lit,
                        line: start,
                    });
                    i = m.max(i + 1);
                }
            }
            continue;
        }
        if is_ident_start(c) {
            let s = i;
            while i < n && is_ident_continue(chars[i]) {
                i += 1;
            }
            out.push(Token {
                tok: Tok::Ident(chars[s..i].iter().collect()),
                line,
            });
            continue;
        }
        if c.is_ascii_digit() {
            while i < n
                && (is_ident_continue(chars[i])
                    || (chars[i] == '.' && i + 1 < n && chars[i + 1].is_ascii_digit()))
            {
                i += 1;
            }
            out.push(Token {
                tok: Tok::Lit,
                line: start,
            });
            continue;
        }
        match c {
            '(' | '[' | '{' => stack.push((c, line)),
            ')' | ']' | '}' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                match stack.pop() {
                    Some((open, _)) if open == want => {}
                    Some((open, at)) => {
                        return Err(LexError {
                            line,
                            what: format!("`{c}` closes `{open}` opened on line {at}"),
                        });
                    }
                    None => {
                        return Err(LexError {
                            line,
                            what: format!("unmatched `{c}`"),
                        });
                    }
                }
            }
            _ => {}
        }
        out.push(Token {
            tok: Tok::Punct(c),
            line,
        });
        i += 1;
    }
    if let Some((open, at)) = stack.pop() {
        return Err(LexError {
            line: at,
            what: format!("unclosed `{open}`"),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idents(src: &str) -> Vec<String> {
        lex(src)
            .unwrap()
            .into_iter()
            .filter_map(|t| match t.tok {
                Tok::Ident(s) => Some(s),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn comments_and_literals_hide_their_contents() {
        let src = "// unsafe\n/* unsafe /* nested unsafe */ */\nlet s = \"unsafe\"; let r = r#\"un\"safe\"#; let c = 'u'; let b = b\"unsafe\";\n";
        assert!(!idents(src).contains(&"unsafe".to_string()));
    }

    #[test]
    fn keyword_outside_literals_is_seen_with_its_line() {
        let toks = lex("fn f() {\n    unsafe { g() }\n}\n").unwrap();
        let at = toks
            .iter()
            .find(|t| t.tok == Tok::Ident("unsafe".into()))
            .unwrap();
        assert_eq!(at.line, 2);
    }

    #[test]
    fn lifetimes_and_chars_and_raw_idents() {
        let ids = idents("fn f<'a>(x: &'a str) -> char { let r#type = '\\''; 'z' }");
        assert!(ids.contains(&"type".to_string()));
        assert!(!ids.contains(&"a".to_string()));
    }

    #[test]
    fn unterminated_and_unbalanced_are_errors() {
        assert!(lex("/* never closed").is_err());
        assert!(lex("let s = \"never closed;").is_err());
        assert!(lex("fn f() { (]").is_err());
        assert!(lex("fn f() {").is_err());
    }

    #[test]
    fn shebang_is_skipped_but_inner_attribute_is_not() {
        assert!(idents("#!/usr/bin/env run\nfn main() {}").contains(&"main".to_string()));
        assert!(idents("#![forbid(unsafe_code)]").contains(&"forbid".to_string()));
    }
}
