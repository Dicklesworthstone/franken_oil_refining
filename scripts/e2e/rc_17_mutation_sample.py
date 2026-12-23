"""Would the tests notice an error in the exact accounting? Change one token, run the tests, count. See rc_17_mutation_sample.sh."""
import argparse, bisect, collections, concurrent.futures, csv, hashlib, json, math, os, pathlib, queue, random, re, shutil, signal, subprocess, sys, time

ROOT = pathlib.Path(__file__).resolve().parents[2]
CRATES = ["forl-balance", "forl-stream", "forl-tankage"]
# These come last: they take the longest.
LATE = ["forl-flowsheet", "forl-world", "forl-unitops"]

# One token for another. The blanks keep generics, references and pattern ranges out.
SWAPS = [(" + ", " - "), (" - ", " + "), (" * ", " / "), (" / ", " * "), (" % ", " / "), (" << ", " >> "), (" >> ", " << "),
         (" += ", " -= "), (" -= ", " += "), (" < ", " <= "), (" <= ", " < "), (" > ", " >= "), (" >= ", " > "), (" == ", " != "), (" != ", " == "),
         (" && ", " || "), (" || ", " && ")]
WORDS = {"true": "false", "false": "true", "min": "max", "max": "min", "is_lt": "is_le", "is_le": "is_lt", "is_gt": "is_ge", "is_ge": "is_gt",
         "is_some": "is_none", "is_none": "is_some", "is_some_and": "is_none_or", "is_none_or": "is_some_and", "any": "all", "all": "any",
         "checked_add": "checked_sub", "checked_sub": "checked_add", "div_euclid": "rem_euclid", "rem_euclid": "div_euclid"}
# What is no code: comments, strings (also raw and of bytes), characters.
QUIET = re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?\'(?:\\.[^\']*|[^\\\'])\'', re.S)


def blanked(text):
    """The text with everything that is no code replaced by blanks of the same length: comments, strings, attributes and unit tests."""
    wipe = lambda found: re.sub(r"[^\n]", " ", found[0])
    text = QUIET.sub(wipe, text)
    out, k = list(text), 0
    while (found := re.compile(r"#!?\[").search(text, k)):
        end = closing(text, found.end() - 1)
        unit_tests = re.sub(r"\s", "", text[found.start():end]) == "#[cfg(test)]"
        if unit_tests:
            stop = min((at for at in (text.find("{", end), text.find(";", end)) if at >= 0), default=len(text))
            end = closing(text, stop) if text[stop:stop + 1] == "{" else stop + 1
        out[found.start():end] = [c if c == "\n" else " " for c in text[found.start():end]]
        k = end
    return "".join(out)


def closing(text, at):
    """The place after the bracket that closes the one at `at`."""
    pairs, depth = {"[": "]", "{": "}"}, 0
    for k in range(at, len(text)):
        depth += (text[k] == text[at]) - (text[k] == pairs[text[at]])
        if depth == 0:
            return k + 1
    return len(text)


def places(crate):
    """Every place in the crate's sources where one token can be another: file, line, column, old, new."""
    found = []
    for path in sorted((ROOT / "crates" / crate / "src").rglob("*.rs")):
        code = blanked(path.read_text())
        starts = [0] + [k + 1 for k, c in enumerate(code) if c == "\n"]
        changes = []
        for old, new in SWAPS:
            changes += [(m.start(1), old.strip(), new.strip()) for m in re.finditer(f"(?<= )({re.escape(old.strip())})(?= )", code.replace("\n", " "))]
        for word in re.finditer(r"(?<![\w'])[A-Za-z_]\w*", code):
            called = code[word.end():word.end() + 1] == "(" and code[word.start() - 1:word.start()] in ".:"
            if word[0] in WORDS and (called or word[0] in ("true", "false")):
                changes.append((word.start(), word[0], WORDS[word[0]]))
        # A number, but no field of a tuple.
        for number in re.finditer(r"(?<![\w.])(\d[\d_]*)((?:[iu](?:8|16|32|64|128|size))?)(?![\w.]*\w)", code):
            changes.append((number.start(1), number[1], str(int(number[1].replace("_", "")) + 1)))
        for number in re.finditer(r"(?<=\.\.)=?(\d[\d_]*)", code):
            changes.append((number.start(1), number[1], str(int(number[1].replace("_", "")) + 1)))
        # A negation taken away. The sign after a name belongs to a macro.
        changes += [(m.start(), "!", "") for m in re.finditer(r"(?<![\w!])!(?=[\w(*&])", code)]
        for at, old, new in sorted(set(changes)):
            line = bisect.bisect_right(starts, at)
            assert path.read_text()[at:at + len(old)] == old, (path, line, old)
            found.append({"crate": crate, "file": str(path.relative_to(ROOT)), "line": line, "column": at - starts[line - 1] + 1, "at": at, "old": old, "new": new})
    return found


def dependents(metadata, crate):
    names = [package["name"] for package in metadata["packages"] if package["source"] is None
             and any(need["name"] == crate and need["kind"] != "dev" for need in package["dependencies"])]
    return sorted(names, key=lambda name: (LATE.index(name) + 1 if name in LATE else 0, name))


class Clone:
    """A clone with a build folder of its own. Only here files are changed."""

    def __init__(self, k, out, commit, limit):
        self.path = out / f"clone-{k}"
        if not self.path.exists():
            subprocess.run(["git", "clone", "-q", "--no-checkout", str(ROOT), str(self.path)], check=True)
        # This clone is the tool's own. A run that was killed may have left its fault in it.
        subprocess.run(["git", "-C", str(self.path), "checkout", "-q", "--force", "--detach", commit], check=True)
        self.targets = pathlib.Path(os.environ.get("CARGO_TARGET_DIR") or out / "targets") / f"mutants-{k}"
        self.commit, self.limit = commit, limit

    def clean(self):
        dirty = subprocess.run(["git", "-C", str(self.path), "status", "--porcelain"], capture_output=True, text=True, check=True).stdout
        head = subprocess.run(["git", "-C", str(self.path), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
        return not dirty and head == self.commit

    def run(self, crates, *more, limit):
        command = ["cargo", "test", "--locked", *more, *(part for crate in crates for part in ("-p", crate))]
        env = dict(os.environ, CARGO_TARGET_DIR=str(self.targets), CARGO_INCREMENTAL="0")
        # A session of its own: if a fault makes a test hang, the test ends with the cargo that started it.
        with subprocess.Popen(command, cwd=self.path, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, errors="replace", start_new_session=True) as job:
            try:
                said, erred = job.communicate(timeout=limit)
            except BaseException:
                os.killpg(job.pid, signal.SIGKILL)
                raise
        return subprocess.CompletedProcess(command, job.returncode, said, erred)

    def test(self, crates, changed=None, to_the_end=False):
        """Compile the crates' tests and run them. Says what happened, which tests failed, and the first words of an error."""
        built = self.run(crates, "--no-run", limit=3600)
        if built.returncode != 0:
            error = next((line for line in built.stderr.splitlines() if re.match(r"error(\[E\d+\])?: ", line)), "")
            # Only if the compiler rejects the changed crate itself is it no program. Anything else is trouble with the machine.
            at_fault = re.search(r"could not compile `([\w-]+)` \(lib", built.stderr)
            trouble = re.search(r"linking with|can't find crate|No such file|No space|signal", built.stderr)
            return ("no program" if at_fault and at_fault[1] == changed and not trouble else "unclear"), [], error[:120]
        try:
            done = self.run(crates, *(["--no-fail-fast"] if to_the_end else []), limit=self.limit)
        except subprocess.TimeoutExpired:
            return "timeout", [], f"no answer in {self.limit} s"
        failed = sorted(set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED", done.stdout, re.M)))
        crash = re.search(r"\(signal: (\d+)", done.stderr)
        if done.returncode == 0:
            return "passed", [], ""
        if failed:
            return "failed", failed, ""
        # A test program that dies says no name. If the machine killed it (9), nobody knows.
        return ("crash", [], f"signal {crash[1]}") if crash and crash[1] != "9" else ("unclear", [], done.stderr[-120:].replace("\n", " "))


def judge(clone, mutant, stages, known):
    """Plant one fault and run the tests until one fails that passed before."""
    path = clone.path / mutant["file"]
    text = path.read_text()
    begin = time.monotonic()
    assert clone.clean() and text[mutant["at"]:mutant["at"] + len(mutant["old"])] == mutant["old"]
    path.write_text(text[:mutant["at"]] + mutant["new"] + text[mutant["at"] + len(mutant["old"]):])
    verdict, by = "survived", ""
    try:
        for crates in stages:
            what, failed, error = clone.test(crates, mutant["crate"])
            new = [name for name in failed if name not in known]
            if what in ("timeout", "crash"):
                verdict, by = f"caught by {what}", f"{' '.join(crates)}: {error}"
            elif new:
                verdict, by = "caught", f"{' '.join(crates)}: {new[0]}"
            elif what in ("no program", "unclear"):
                verdict, by = what, error
            else:
                continue
            break
    finally:
        path.write_text(text)
    return {**{key: mutant[key] for key in ("id", "crate", "file", "line", "column", "old", "new")}, "verdict": verdict, "by": by, "seconds": round(time.monotonic() - begin)}


def upper_bound(k, n):
    """Clopper and Pearson's exact one-sided 95% bound on a rate of which k in n were seen."""
    if k >= n:
        return 1.0
    low, high = k / n, 1.0
    for _ in range(60):
        p = (low + high) / 2
        tail = sum(math.comb(n, j) * p**j * (1 - p) ** (n - j) for j in range(k + 1))
        low, high = (p, high) if tail > 0.05 else (low, p)
    return high


def main(out, each, seed, workers, reading, only, at, tests_of, limit):
    out = pathlib.Path(out).resolve()
    (out / "verdicts").mkdir(parents=True, exist_ok=True)
    git = lambda *args: subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True, check=True).stdout.strip()
    commit = git("rev-parse", "HEAD")
    if git("status", "--porcelain", "--", "crates", "Cargo.lock", "Cargo.toml", "scripts/e2e"):
        sys.exit("the sources have changes that are in no commit")
    tool = hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()

    # The draw comes before the first run and is written down. Whoever goes on with it must have drawn the same.
    rng, drawn, chosen = random.Random(seed), {}, []
    for crate in CRATES:
        all_places = places(crate)
        chosen += [{"id": name, **place} for place in all_places if (name := f"{place['file']}:{place['line']}:{place['column']}") in at]
        order = rng.sample(all_places, len(all_places))
        drawn[crate] = [{"id": f"{crate.removeprefix('forl-')}-{k + 1}", **mutant} for k, mutant in enumerate(order)]
    head = {"commit": commit, "tool_sha256": tool, "seed": seed, "each": each, "rustc": subprocess.run(["rustc", "-V"], cwd=ROOT, capture_output=True, text=True).stdout.strip(),
            "places": {crate: len(rows) for crate, rows in drawn.items()},
            "draw_sha256": hashlib.sha256(json.dumps(drawn, sort_keys=True).encode()).hexdigest()}
    if (out / "draw.json").exists():
        if json.loads((out / "draw.json").read_text()) != head:
            sys.exit(f"{out} holds another draw. Give another folder.")
    else:
        (out / "draw.json").write_text(json.dumps(head, indent=1) + "\n")
        (out / "order.csv").write_text("id,file,line,column,old,new\n" + "".join(
            f"{m['id']},{m['file']},{m['line']},{m['column']},{m['old']},{m['new']}\n" for rows in drawn.values() for m in rows))
    print(json.dumps(head))

    metadata = json.loads(subprocess.run(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT, capture_output=True, text=True, check=True).stdout)
    needs = {crate: dependents(metadata, crate) for crate in CRATES}
    stages = {crate: [[crate], [name for name in needs[crate] if name not in LATE], *([name] for name in needs[crate] if name in LATE)] for crate in CRATES}
    stages = {crate: [stage for stage in rows if stage] for crate, rows in stages.items()}
    if tests_of:
        stages = {crate: [[tests_of]] for crate in CRATES}
    print("tests of:", json.dumps(stages))

    all_clones = [Clone(k, out, commit, limit) for k in range(workers)]
    clones = queue.Queue()
    for clone in all_clones:
        clones.put(clone)
    base_file = out / "unchanged.json"
    if not base_file.exists():
        clone = clones.get()
        what, failed, error = clone.test(sorted({name for rows in stages.values() for stage in rows for name in stage}), to_the_end=True)
        clones.put(clone)
        if what not in ("passed", "failed"):
            sys.exit(f"the unchanged tree does not run: {what} {error}")
        base_file.write_text(json.dumps(failed) + "\n")
    # The crates from outside compile once. The other build folders begin as copies of the first.
    for clone in all_clones[1:]:
        if all_clones[0].targets.exists() and not clone.targets.exists():
            shutil.copytree(all_clones[0].targets, clone.targets, symlinks=True)
    known = set(json.loads(base_file.read_text()))
    print(f"the unchanged tree fails in {len(known)} tests: {sorted(known)}", flush=True)

    def verdict_of(mutant):
        path = out / "verdicts" / f"{mutant['id'].replace('/', '_')}.json"
        if not path.exists():
            clone = clones.get()
            try:
                row = judge(clone, mutant, stages[mutant["crate"]], known)
            finally:
                clones.put(clone)
            if row["verdict"] == "unclear":
                # Nothing is known then. It is run again the next time.
                return row
            part = path.with_suffix(".part")
            part.write_text(json.dumps(row) + "\n")
            part.rename(path)
        return json.loads(path.read_text())

    say = lambda row: print(f"{row['id']} {row['file']}:{row['line']} `{row['old']}` to `{row['new']}`: {row['verdict']} {row['by']} ({row['seconds']} s)", flush=True)
    if at:
        if missing := at - {mutant["id"] for mutant in chosen}:
            sys.exit(f"nothing to change at {sorted(missing)}")
        with concurrent.futures.ThreadPoolExecutor(workers) as pool:
            rows = list(pool.map(verdict_of, chosen))
        for row in rows:
            say(row)
        return 0 if all(row["verdict"].startswith("caught") for row in rows) else 8

    # In the order of the draw, until so many of each crate were programs. One that does not compile is no fault that a test could find.
    rows = {crate: [] for crate in CRATES}
    with concurrent.futures.ThreadPoolExecutor(workers) as pool:
        asked = dict.fromkeys(CRATES, 0)
        while True:
            want = {crate: each - sum(row["verdict"] not in ("no program",) for row in rows[crate]) for crate in CRATES}
            jobs = [mutant for crate in CRATES for mutant in drawn[crate][asked[crate]:asked[crate] + want[crate]]]
            if not jobs or (only and any(rows.values())):
                break
            for crate in CRATES:
                asked[crate] += want[crate]
            for row in pool.map(verdict_of, [mutant for mutant in jobs if not only or mutant["id"] in only]):
                rows[row["crate"]].append(row)
                say(row)
    table = [row for crate in CRATES for row in rows[crate]]
    with (out / "mutants.csv").open("w", newline="") as file:
        writer = csv.DictWriter(file, list(table[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(table)

    # What a reader made of the survivors. One that nobody has read, or nobody could judge, counts as survived.
    read = {row["id"]: row for row in csv.DictReader(open(reading))} if reading else {}
    print("\ncrate | tried | no program | faults | caught | equivalent | survived | rate | at most (95%)")
    total = collections.Counter()
    for crate in [*CRATES, "all"]:
        mine = [row for row in table if crate in (row["crate"], "all")]
        faults = [row for row in mine if row["verdict"] != "no program"]
        caught = sum(row["verdict"].startswith("caught") for row in faults)
        same = sum(row["verdict"] == "survived" and read.get(row["id"], {}).get("class") == "equivalent" for row in faults)
        left, n = len(faults) - caught - same, len(faults) - same
        print(f"{crate} | {len(mine)} | {len(mine) - len(faults)} | {len(faults)} | {caught} | {same} | {left} | {100 * left / n:.1f}% | {100 * upper_bound(left, n):.1f}%")
    for row in table:
        if not row["verdict"].startswith(("caught", "no program")):
            total[read.get(row["id"], {}).get("class", "not read yet")] += 1
    print("survivors by class:", dict(total))
    return 8 if any(row["verdict"] == "unclear" for row in table) or total["not read yet"] else 0


if __name__ == "__main__":
    asked = argparse.ArgumentParser(description=__doc__)
    asked.add_argument("out")
    asked.add_argument("--each", type=int, default=100, help="so many faults of each crate")
    asked.add_argument("--seed", type=int, default=20261223)
    asked.add_argument("--workers", type=int, default=6, help="so many clones, each with a build folder of its own")
    asked.add_argument("--read", help="a table with the columns id, class, reason: what a reader made of the survivors")
    asked.add_argument("--only", help="run only these faults of the draw, with commas between them")
    asked.add_argument("--at", help="no sample but these places, as file:line:column with commas between them")
    asked.add_argument("--tests-of", help="run the tests of this crate only, not those of the changed crate and of the crates that use it")
    # The slowest test needs four minutes on a busy machine.
    asked.add_argument("--limit", type=int, default=1200, help="so many seconds for one stage of tests, without compiling")
    given = asked.parse_args()
    several = lambda words: set(words.split(",")) if words else set()
    sys.exit(main(given.out, given.each, given.seed, given.workers, given.read, several(given.only), several(given.at), given.tests_of, given.limit))
