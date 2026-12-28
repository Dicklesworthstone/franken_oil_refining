#!/usr/bin/env python3
"""Does every number built into a unit model say where it comes from?

    check_labels.py [--list LABEL] [--summary] [--json RECORD] [FILE ...]
    check_labels.py --self-test

A number that a model brings along, instead of taking it from the caller, carries a label in a comment:

    numbers: published (SOURCE)    printed in that source
    numbers: fitted (TO WHAT)      set so that the model meets that record
    numbers: invented              chosen here; nobody can point to a source. A reason may follow in brackets
    numbers: exact                 a definition, a conversion, geometry or stoichiometry
    numbers: solver                a tolerance, step, limit or start of the arithmetic

The label stands on the number's line or in the comment right above it. Above something that opens a bracket at the end of its
line (a function, a table, a card) it holds to the closing bracket, and a label further in overrides it.

Looked at: numbers with a decimal point or an exponent, in the code of the unit crates, without their tests. Free of a label:
0, 1, 2, 0.5, powers of ten, 3600 and 273.15. Integers are not looked at, except in a constant that is declared as f64.
Examples and the refinery in forl-archetype need one label in the text at their head, for all their inputs. There `numbers: none (WHY)` is a label too.

Prints FILE:LINE: NUMBER for each one without a label. Exit: 0 none | 1 some | 2 a label that is no label. --json also writes
the result as a record that a close can cite.
"""
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCES = ["crates/forl-unitops/src", "crates/forl-flowsheet/src", "crates/forl-tankage/src"]
ASSEMBLY = "crates/forl-archetype/src"  # FORL's refinery: a file for each program that it was
EXAMPLES = ["crates/forl-unitops/examples/*.rs", "crates/forl-flowsheet/examples/*.rs", f"{ASSEMBLY}/*.rs", f"{ASSEMBLY}/**/mod.rs"]
LABELS = {"published": True, "fitted": True, "invented": False, "exact": False, "solver": False}  # must it say more?
LABEL = re.compile(r"numbers: *([a-z]+)(?: *\(([^)]*)\))?", re.I)
NUMBER = re.compile(r"(?<![\w.\"])(\d[\d_]*(?:\.\d[\d_]*(?:e-?\d+)?|e-?\d+))(?:_?f64)?(?![\w.])")
FREE = {0.0, 1.0, 2.0, 0.5, 3600.0, 273.15}


def split(line):
    """The code and the comment of a line. Quoted text is blanked, so that a number in a message does not count."""
    out, quoted, i = [], False, 0
    while i < len(line):
        c = line[i]
        if quoted:
            if c == "\\":
                out.append("  ")
                i += 2
                continue
            quoted = c != '"'
            out.append('"' if c == '"' else " ")
        elif c == '"':
            quoted = True
            out.append(c)
        elif line.startswith("//", i):
            return "".join(out), line[i:]
        else:
            out.append(c)
        i += 1
    return "".join(out), ""


def free(text):
    value = float(text.replace("_", ""))
    mantissa = f"{value:e}".split("e")[0]
    return value in FREE or float(mantissa) == 1.0


def read_label(comment, where, bad):
    found = LABEL.search(comment)
    if not found:
        return None
    word, more = found[1].lower(), (found[2] or "").strip()
    if word not in LABELS or (LABELS[word] and not more):
        bad.append(f"{where}: {found[0]}")
        return None
    return word


def without_tests(lines):
    """Blank every item that stands under #[cfg(test)]."""
    out, i = list(lines), 0
    while i < len(out):
        if out[i].strip().startswith("#[cfg(test)]"):
            indent = len(out[i]) - len(out[i].lstrip())
            j = i + 1
            while j < len(out) and out[j].strip().startswith("#["):
                j += 1
            if not out[j].rstrip().endswith(";"):
                while j < len(out) and out[j].rstrip() != " " * indent + "}":
                    j += 1
            for k in range(i, min(j + 1, len(out))):
                out[k] = ""
            i = j
        i += 1
    return out


def scan(name, text, bad):
    """Yields (line number, number, label or None)."""
    waiting, open_labels, in_constant = None, [], False
    for n, line in enumerate(without_tests(text.split("\n")), 1):
        code, comment = split(line)
        label = read_label(comment, f"{name}:{n}", bad)
        if not code.strip():
            if comment:
                waiting = label or waiting
            else:
                waiting = None
            continue
        indent = len(code) - len(code.lstrip())
        if code.strip().startswith("#["):
            continue
        while open_labels and (indent < open_labels[-1][0] or (indent == open_labels[-1][0] and code.strip()[0] in ")]}")):
            closing = indent == open_labels[-1][0]
            held = open_labels.pop()[1]
            if closing:
                label = label or held
                break
        here = label or waiting or (open_labels[-1][1] if open_labels else None)
        if re.search(r"\b(const|static) \w+: .*f64", code):
            in_constant = True
        pattern = re.compile(r"(?<![\w.\"])(\d[\d_]*(?:\.\d[\d_]*)?(?:e-?\d+)?)(?:_?f64)?(?![\w.])") if in_constant else NUMBER
        body = re.sub(r"\[(f64|\[f64; \d+\]|\w+); \d+\]", "", code) if in_constant else code
        for found in pattern.finditer(body):
            if not free(found[1]):
                yield n, found[1], here
        if code.rstrip().endswith(";"):
            in_constant = False
        if code.rstrip()[-1] in "{[(":
            if label or waiting:
                open_labels.append((indent, label or waiting))
            waiting = None
        elif code.rstrip()[-1] in ";,}":
            waiting = None


def head_label(name, text, bad):
    head = []
    for line in text.split("\n"):
        if not line.startswith("//!"):
            break
        head.append(line[3:])
    head = " ".join(head)
    return "none" if re.search(r"numbers: none \([^)]+\)", head) else read_label(head, name, bad)


SELF_TEST = '''
/// A card. numbers: published (Somebody 1999, table 2)
const TABLE: [f64; 3] = [
    3.5, 7.0,
    11.0, // numbers: fitted (to day 3)
];
const BARE: f64 = 42.0;
fn law(x: f64) -> f64 {
    // numbers: invented
    let a = 0.37 * x;
    let b = 0.41 * a; // numbers: solver
    a + b * 6.25 + 1000.0 + 0.5
}
/// numbers: exact
impl Default for Card {
    fn default() -> Self {
        Self { heat: 12.5, text: "7.7" }
    }
}
fn after() -> f64 { 8.25 }
#[cfg(test)]
mod tests {
    fn t() { assert_eq!(9.75, 9.75); }
}
'''
SELF_TEST_WANTED = [
    ("3.5", "published"), ("7.0", "published"), ("11.0", "fitted"), ("42.0", None), ("0.37", "invented"), ("0.41", "solver"),
    ("6.25", None), ("12.5", "exact"), ("8.25", None),
]


def self_test():
    bad = []
    got = [(number, label) for _, number, label in scan("planted", SELF_TEST, bad)]
    ok = got == SELF_TEST_WANTED and not bad
    print(f"planted card: {'ok' if ok else f'got {got}, bad {bad}'}")
    for text in ["let a = 3.5; // numbers: published", "let a = 3.5; // numbers: guessed (by me)"]:
        bad = []
        found = list(scan("planted", text, bad))
        caught = len(bad) == 1 and found == [(1, "3.5", None)]
        print(f"planted label {text.split('// ')[1]!r}: {'refused' if caught else f'not refused: {found}, {bad}'}")
        ok = ok and caught
    missing = head_label("planted", "//! An example.\nfn main() {}", [])
    print(f"planted example without a label: {'found' if missing is None else 'missed'}")
    return ok and missing is None


def main(arguments):
    if arguments == ["--self-test"]:
        return 0 if self_test() else 1
    listed = arguments[arguments.index("--list") + 1] if "--list" in arguments else None
    if listed is not None and listed not in LABELS:
        sys.exit(f"--list takes one of {', '.join(LABELS)}")
    named = [ROOT / a for a in arguments if a.endswith(".rs")]
    whole = lambda f: "examples" in f.parts or "forl-archetype" in f.parts
    models = [f for f in named if not whole(f)] if named else [f for d in SOURCES for f in sorted((ROOT / d).rglob("*.rs"))]
    examples = [f for f in named if whole(f)] if named else [f for pattern in EXAMPLES for f in sorted(ROOT.glob(pattern))]
    bad, bare, counts = [], [], {}
    for file in models:
        name = str(file.relative_to(ROOT))
        for n, number, label in scan(name, file.read_text(), bad):
            counts.setdefault(name, dict.fromkeys(LABELS, 0))
            if label is None:
                bare.append(f"{name}:{n}: {number}")
            else:
                counts[name][label] += 1
                if label == listed:
                    print(f"{name}:{n}: {number} {label}")
    for file in examples:
        name = str(file.relative_to(ROOT))
        if head_label(name, file.read_text(), bad) is None:
            bare.append(f"{name}:1: no label at the head")
    for line in bare:
        print(line)
    if "--summary" in arguments:
        for name, by_label in counts.items():
            print(f"{name}: " + ", ".join(f"{v} {k}" for k, v in by_label.items() if v))
    total = {k: sum(c[k] for c in counts.values()) for k in LABELS}
    print(f"{len(models)} model files, {len(examples)} examples: " + ", ".join(f"{v} {k}" for k, v in total.items())
          + f", {len(bare)} without a label, {len(bad)} wrong labels")
    for line in bad:
        print(f"not a label: {line}")
    code = 2 if bad else 1 if bare else 0
    if "--json" in arguments:
        commit = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
        record = {"check": "number label check", "commit": commit, "exit": code, "problems": bare + bad, "self_test": self_test(),
                  "examples": len(examples), "counts": total, "files": {n: {k: v for k, v in c.items() if v} for n, c in counts.items()}}
        with open(arguments[arguments.index("--json") + 1], "x", encoding="utf-8") as out:
            json.dump(record, out, indent=1)
            out.write("\n")
        code = code if record["self_test"] else max(code, 1)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
