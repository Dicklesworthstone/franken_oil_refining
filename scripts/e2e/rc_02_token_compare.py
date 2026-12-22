#!/usr/bin/env python3
"""Does a formatting commit change nothing but layout? (RC-02.2)

  rc_02_token_compare.py --commit SHA [--out FILE.jsonl]    every .rs file of SHA against its parent
  rc_02_token_compare.py --worktree [--out FILE.jsonl]      every changed .rs file against HEAD
  rc_02_token_compare.py --self-test

Each file is split into Rust tokens, and the two token trees must be equal once the changes rustfmt makes besides white
space are undone on both sides:
- the order of neighbouring `use` items and of neighbouring `mod name;` items, and of the names inside a `use` list, and
  the braces of a list with one name;
- a trailing comma, also in generics and `where` clauses, except the one that makes `(a,)` a tuple;
- the braces of a match arm or a closure whose body is one expression or one `return`, and the comma after an arm that ends
  in a brace;
- the semicolon after a `return`, `break` or `continue` that ends a block.
Comments are compared as a sequence of their own, because rustfmt may move one across a comma; their inner white space is
folded. Everything else that differs is a finding: a doubled or missing statement, another literal, operator or name.

Prints one JSON line per file that differs, and a summary. Exit: 0 equal | 5 unreadable | 8 a difference.
"""
import argparse
import json
import re
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor

TOKEN = re.compile(r"""
    (?P<space>\s+)
  | (?P<line>//[^\n]*)
  | (?P<block>/\*)
  | (?P<raw>(?:br|cr|r)(?P<hash>\#*)"(?s:.*?)"(?P=hash))
  | (?P<string>[bc]?"(?:[^"\\]|\\(?s:.))*")
  | (?P<char>b?'(?:[^'\\\n]|\\(?:x[0-9a-fA-F]{2}|u\{[^}]*\}|.))')
  | (?P<life>'[A-Za-z_][A-Za-z0-9_]*)
  | (?P<number>[0-9][0-9A-Za-z_]*(?:\.[0-9][0-9A-Za-z_]*|\.(?![.A-Za-z_]))?(?:(?<=[eE])[+-][0-9_]+)?)
  | (?P<name>(?:r\#)?[^\W\d]\w*)
  | (?P<op>\.\.=|\.\.\.|<<=|::|->|=>|==|!=|<=|&&|\|\||\.\.|[-+*/%^&|]=|<<|[^\s\w])
""", re.VERBOSE)
CLOSE = {"(": ")", "[": "]", "{": "}"}
ENDS = {"return", "break", "continue"}


class Bad(ValueError):
    pass


def lex(text):
    """(code tokens, comments)."""
    code, comments, at = [], [], 0
    while at < len(text):
        m = TOKEN.match(text, at)
        if m is None:
            raise Bad(f"no token at offset {at}: {text[at:at + 30]!r}")
        kind, at = m.lastgroup if m.lastgroup != "hash" else "raw", m.end()
        if kind == "space":
            continue
        if kind == "block":
            depth, start = 1, m.start()
            while depth:
                n = re.compile(r"/\*|\*/").search(text, at)
                if n is None:
                    raise Bad("an open block comment")
                depth, at = depth + (1 if n.group() == "/*" else -1), n.end()
            comments.append(" ".join(text[start:at].split()))
        elif kind == "line":
            comments.append(" ".join(m.group().split()))
        elif kind == "number" and code and code[-1] == "." and "." in m.group():
            left, right = m.group().split(".")  # `pair.0.1` is two field names, not a float
            code += [left, ".", right]
        else:
            code.append(m.group())
    return code, comments


def tree(code):
    """Nested groups: a token is a str, a group is (open, [items])."""
    stack = [("", [])]
    for t in code:
        if t in CLOSE:
            stack.append((t, []))
        elif t in CLOSE.values():
            opened, items = stack.pop()
            if not stack or CLOSE.get(opened) != t:
                raise Bad(f"unbalanced {t}")
            stack[-1][1].append((opened, items))
        else:
            stack[-1][1].append(t)
    if len(stack) != 1:
        raise Bad("an open delimiter")
    return stack[0][1]


def flat(items):
    out = []
    for x in items:
        if isinstance(x, tuple):
            out += [x[0], *flat(x[1]), CLOSE[x[0]]]
        else:
            out.append(x)
    return out


def split_commas(items):
    out, cur = [], []
    for x in items:
        if x == ",":
            out.append(cur)
            cur = []
        else:
            cur.append(x)
    return out + [cur] if cur else out


def use_tree(items):
    """A `use` path with sorted lists; `{a}` is `a`."""
    out = []
    for x in items:
        if isinstance(x, tuple) and x[0] == "{":
            parts = sorted((use_tree(p) for p in split_commas(x[1])), key=flat)
            if len(parts) == 1 and parts[0] != ["self"]:
                out += parts[0]
            else:
                out.append(("{", [y for p in parts for y in [*p, ","]]))
        else:
            out.append(x)
    return out


def item_start(items, at):
    """The index after the attributes and visibility that begin at `at`."""
    while at + 1 < len(items) and items[at] == "#" and isinstance(items[at + 1], tuple) and items[at + 1][0] == "[":
        at += 2
    if at < len(items) and items[at] == "pub":
        at += 1
        if at < len(items) and isinstance(items[at], tuple) and items[at][0] == "(":
            at += 1
    return at


def sort_items(items):
    """Sort each run of neighbouring `use …;` items, and each run of neighbouring `mod name;` items."""
    out, run, kind, at = [], [], None, 0
    while at < len(items):
        head = item_start(items, at)
        word = items[head] if head < len(items) else None
        end = None
        if word == "use":
            end = next((i for i in range(head, len(items)) if items[i] == ";"), None)
        elif word == "mod" and head + 2 < len(items) and items[head + 2] == ";":
            end = head + 2
        if end is None or word != kind:
            out += [y for r in sorted(run, key=flat) for y in r]
            run, kind = [], None
        if end is None:
            out.append(items[at])
            at += 1
            continue
        kind = word
        run.append(use_tree(items[at:end + 1]) if word == "use" else items[at:end + 1])
        at = end + 1
    return out + [y for r in sorted(run, key=flat) for y in r]


def is_expression(items):
    """A block body that is one expression: not empty, no statement in it."""
    return bool(items) and ";" not in items and items[0] not in ("let", "use", "#")


def in_where(out):
    """Does `out` end inside a `where` clause?"""
    for x in reversed(out):
        if x == "where":
            return True
        if x == ";" or isinstance(x, tuple) and x[0] == "{":
            return False
    return False


def normal(items, opened="", before=None):
    out = []
    for i, x in enumerate(items):
        if out and out[-1] == "," and (x == ">" or (x == ";" or isinstance(x, tuple) and x[0] == "{") and in_where(out)):
            out.pop()
        if isinstance(x, tuple):
            prev = items[i - 1] if i else None
            body = normal(x[1], x[0], prev)
            if (x[0] == "{" and out and out[-1] in ("=>", "|", "||") and body and isinstance(body[0], str)
                    and body[0] in ENDS and body[-1] == ";" and body.count(";") == 1):
                body = body[:-1]
            if x[0] == "{" and out and out[-1] in ("=>", "|", "||") and is_expression(body):
                arm = out[-1] == "=>"
                out += body
                if arm and i + 1 < len(items) and items[i + 1] != ",":
                    out.append(",")
                continue
            out.append((x[0], body))
            # an arm that ends in a brace needs no comma
            if x[0] == "{" and opened == "{" and len(out) > 1 and out[-2] == "=>" and i + 1 < len(items) and items[i + 1] != ",":
                out.append(",")
        else:
            out.append(x)
    if opened in ("{", ""):
        out = sort_items(out)
    if opened == "{" and out:
        last = max((i for i, x in enumerate(out) if x == ";" or isinstance(x, tuple) and x[0] == "{"), default=-1)
        if last + 1 < len(out) and isinstance(out[last + 1], str) and out[last + 1] in ENDS:
            out.append(";")
    if out and out[-1] == ",":
        called = isinstance(before, tuple) or before is not None and (re.match(r"[\w>!?]", before[-1]) is not None
                                                                      and before not in ENDS | {"in", "match", "if", "else"})
        if not (opened == "(" and not called and out.count(",") == 1):
            out.pop()
    return out


def compare(old, new):
    """None when equal, else what differs first."""
    (a, ca), (b, cb) = lex(old), lex(new)
    x, y = flat(normal(tree(a))), flat(normal(tree(b)))
    for what, p, q in (("code", x, y), ("comment", ca, cb)):
        if p != q:
            n = next((i for i, (s, t) in enumerate(zip(p, q)) if s != t), min(len(p), len(q)))
            return {"differs": what, "tokens": [len(p), len(q)], "old": " ".join(p[max(0, n - 6):n + 6])[:200],
                    "new": " ".join(q[max(0, n - 6):n + 6])[:200]}
    return None


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, check=True).stdout


def one(job):
    path, old, new = job
    try:
        before = git("show", f"{old}:{path}").decode()
        after = git("show", f"{new}:{path}").decode() if new else open(path, encoding="utf-8").read()
        found = compare(before, after)
    except (Bad, UnicodeDecodeError) as e:
        return {"file": path, "unreadable": str(e)}
    except subprocess.CalledProcessError:
        return {"file": path, "differs": "file", "detail": "added or removed"}
    return {"file": path, **found} if found else None


def self_test():
    base = """//! head
use b::{d, c};
use a::x;
mod two;
mod one;
// kept
fn f(v: &[u8]) -> (u8,) {
    let g = |x| { x + 1 };
    step(&v, "a  b", 'x', 0x1F);
    match v.len() { 0 => { 1 } 1 => { g(2); 3 } 2 => return pair.0.1, _ => return (4,) }
}
fn h<A, B>(a: A) -> Result<A, B> where A: Copy { a }
"""
    laid = """//! head
use a::x;
use b::{c, d};
mod one;
mod two;
// kept
fn f(v: &[u8]) -> (u8,) {
    let g = |x| x + 1;
    step(
        &v, "a  b", 'x', 0x1F,
    );
    match v.len() {
        0 => 1,
        1 => {
            g(2);
            3
        }
        2 => {
            return pair.0 .1;
        }
        _ => return (4,),
    }
}
fn h<A, B,>(a: A) -> Result<A, B,>
where
    A: Copy,
{
    a
}
"""
    planted = {
        "a doubled statement": laid.replace("            g(2);\n", "            g(2);\n            g(2);\n"),
        "a lost statement": laid.replace("            g(2);\n", ""),
        "another literal": laid.replace("0x1F", "0x1E"),
        "white space inside a string": laid.replace('"a  b"', '"a b"'),
        "a tuple that became its element": laid.replace("(4,)", "(4)"),
        "another operator": laid.replace("x + 1", "x - 1"),
        "a lost comment": laid.replace("// kept\n", ""),
        "a lost import": laid.replace("{c, d}", "{c}"),
        "two arms exchanged": laid.replace("        0 => 1,\n", "        0 => 3,\n"),
        "another field": laid.replace("pair.0 .1", "pair.0 .2"),
        "a doubled return": laid.replace("            return pair.0 .1;\n", "            return pair.0 .1;\n" * 2),
        "a lost return": laid.replace("return pair", "pair"),
        "a lost bound": laid.replace("where\n    A: Copy,\n", ""),
        "a doubled file": laid + laid,
    }
    assert compare(base, laid) is None, compare(base, laid)
    for name, text in planted.items():
        assert text != laid, name
        assert compare(base, text) is not None, name
    print(json.dumps({"self_test": "pass", "honest": 1, "planted": len(planted)}))
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--commit")
    p.add_argument("--worktree", action="store_true")
    p.add_argument("--self-test", action="store_true")
    p.add_argument("--out")
    a = p.parse_args()
    if a.self_test:
        return self_test()
    if bool(a.commit) == a.worktree:
        p.error("give --commit SHA or --worktree")
    old, new = (f"{a.commit}^", a.commit) if a.commit else ("HEAD", None)
    names = git("diff", "--name-only", "-z", old, *([new] if new else [])).decode().split("\0")
    rust, other = [n for n in names if n.endswith(".rs")], [n for n in names if n and not n.endswith(".rs")]
    with ProcessPoolExecutor() as pool:
        rows = [r for r in pool.map(one, [(n, old, new) for n in rust], chunksize=8) if r]
    rows += [{"file": n, "differs": "file", "detail": "not a Rust file"} for n in other]
    commit = git("rev-parse", a.commit).decode().strip() if a.commit else "worktree"
    rows.append({"summary": "token comparison", "commit": commit, "files": len(rust), "findings": len(rows)})
    lines = "".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows)
    if a.out:
        with open(a.out, "w", encoding="utf-8") as fh:
            fh.write(lines)
    print(lines, end="")
    return 5 if any("unreadable" in r for r in rows) else 8 if len(rows) > 1 else 0


if __name__ == "__main__":
    sys.exit(main())
