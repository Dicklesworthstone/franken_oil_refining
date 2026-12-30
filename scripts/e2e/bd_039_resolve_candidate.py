"""Steps 2 to 5 of scripts/e2e/bd_039_resolve_candidate.sh, which describes them.

bd_039_resolve_candidate.py XTASK CARGO_DENY WORK OUT TRIPLE [OTHER_LOCK]     (run at the repository's root)

Exit 0, or the number of the first step that does not hold, or 9 if this script itself fails.
"""

import json
import pathlib
import subprocess
import sys
import time
import tomllib
import traceback

XTASK, CARGO_DENY, WORK, OUT, TRIPLE = sys.argv[1:6]
OTHER = sys.argv[6] if len(sys.argv) > 6 else ""
WORK, OUT = pathlib.Path(WORK), pathlib.Path(OUT)
LOCK = OUT / "franken-stack.lock"
FRANKENSIM = "https://github.com/Dicklesworthstone/frankensim.git"
ROOTS = [(str(WORK), "$SCRATCH"), (str(pathlib.Path.cwd()), "."), (str(pathlib.Path.home()), "$HOME")]
GATE = (OUT / "gate.jsonl").open("w")


def scrub(text):
    for path, name in ROOTS:
        text = text.replace(path, name)
    return text


def say(step, name, ok, arm="G-SUB-RESOLVE candidate", control="honest", clause=None, **detail):
    """One line of the gate's record. `control` is `planted` where the step wants a refusal. `clause` is the clause of
    G-SUB-RESOLVE that the line is about, under forl-vv's name for it."""
    line = {
        "bead": "BD-039", "log_profile": "gate", "step": step, "name": name, "control": control, "holds": ok, "gate": {"arm": arm},
        "host": {"scope": "native", "triple": TRIPLE}, "detail": detail, "test": "scripts/e2e/bd_039_resolve_candidate.sh",
        "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "verifier": {"id": "xtask check-deps", "trust_root": "deny.toml, registries/crates.toml, Cargo.lock"},
    }
    if clause:
        line["clause"] = clause
    GATE.write(scrub(json.dumps(line, sort_keys=True)) + "\n")
    GATE.flush()
    print(f"step {step}: {name}: {'holds' if ok else 'DOES NOT HOLD ' + json.dumps(detail)[:600]}")
    if not ok:
        sys.exit(step)


def run(*args):
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return done.returncode, done.stdout, done.stderr


def check_deps(*args):
    """`xtask check-deps ARGS`: its exit and its lines by kind."""
    code, out, err = run(XTASK, "check-deps", *args)
    kinds = {}
    for line in out.splitlines():
        value = json.loads(line)
        kinds.setdefault(value["kind"], []).append(value)
    return code, kinds, err


def toml(path):
    return tomllib.loads(pathlib.Path(path).read_text())


def write_lines(name, values):
    (OUT / name).write_text("".join(json.dumps(v, sort_keys=True) + "\n" for v in values))


def bans(policy, registry):
    """Step 2: cargo-deny, which shares no code with xtask, over the ban list that xtask reads."""
    banned = [c for ban in policy["ban"] for c in ban["crates"] if "*" not in c]
    linked = "serde_json"

    def deny(names, name):
        rows = [f'  {{ crate = "{n}" }},' for n in names]
        rows.append('  { crate = "asupersync", deny-multiple-versions = true },')
        config = WORK / name
        config.write_text("\n".join([
            "[graph]", f"targets = {json.dumps(policy['targets'])}", "all-features = true", "exclude-dev = true", "[bans]",
            'multiple-versions = "allow"', "deny = [", *rows, "]", "[sources]", 'unknown-registry = "deny"', 'unknown-git = "deny"',
            "[sources.allow-org]", 'github = ["Dicklesworthstone"]', ""]))
        return run(CARGO_DENY, "--all-features", "--locked", "check", "--config", config, "bans", "sources")

    code, out, err = deny(banned, "deny.toml")
    (OUT / "cargo_deny.txt").write_text(scrub(f"# cargo deny check bans sources; {len(banned)} banned names\n" + out + err))
    say(2, "cargo-deny finds no banned crate, one asupersync and no unknown source", code == 0, clause="no_legacy_or_mutable_path", exit=code, tail=err[-400:])
    code, _, err = deny([*banned, linked], "planted.toml")
    say(2, "the same check refuses a crate that is linked", code != 0 and linked in err, control="planted", clause="no_legacy_or_mutable_path", exit=code)


def candidate(policy, registry):
    """Step 3: the candidate, INT-AS-001's record and the inventory."""
    # xtask sees that there is a Cargo.lock. Whether it is a tracked one, git knows.
    known, _, _ = run("git", "ls-files", "--error-unmatch", "Cargo.lock")
    same, _, err = run("git", "diff", "--quiet", "HEAD", "--", "Cargo.lock")
    say(3, "git tracks Cargo.lock, and it is the one of the revision", known == 0 and same == 0, clause="one_asupersync",
        tracked=known == 0, unchanged=same == 0, stderr=err[-300:])
    code, said, err = check_deps("--inventory", "--int-as-001", "--deny-output", OUT / "cargo_deny.txt", "--write-lock", LOCK)
    say(3, "check-deps finds nothing and writes the candidate", code == 0, clause="no_legacy_or_mutable_path", exit=code, findings=said.get("finding", [])[:5], stderr=err[-400:])
    record = said["int"][0]
    (OUT / "int_as_001.json").write_text(json.dumps(record, indent=1, sort_keys=True) + "\n")
    say(3, "INT-AS-001 has one package id at every target", record["status"] == "PASS" and len(record["targets"]) == len(policy["targets"]),
        arm="INT-AS-001 candidate", clause="one_asupersync", status=record["status"])
    inventory = said["inventory"]
    write_lines("check_deps_inventory.jsonl", inventory)
    rows = {u["name"] for u in registry["upstream"]}
    say(3, "the inventory has every row of the registry", rows <= {r["foundation"] for r in inventory},
        packages=sum("files" in r for r in inventory), unsafe=sum(r.get("unsafe", 0) for r in inventory))
    return toml(LOCK)


def ways(tree, own):
    """The packages in an inverted tree that are not `own`."""
    return {line.split()[0] for line in tree.splitlines() if line.strip()} - own


def fs_qty(lock, registry):
    """Step 3: each way to fs-qty, with cargo's own inverted tree for this host as the check."""
    code, metadata, err = run("cargo", "metadata", "--locked", "--no-deps", "--format-version", "1")
    say(3, "cargo knows the workspace's members", code == 0, exit=code, stderr=err[-300:])
    members = {p["name"] for p in json.loads(metadata)["packages"]}
    tests_only = {c["name"] for c in registry["crate"] if c["layer"] == "T"} & members
    record = []
    for name, edges, more in [
        ("production", "normal,build", [a for m in sorted(tests_only) for a in ("--exclude", m)]),
        ("dev", "normal,build,dev", ["--all-features"]),
    ]:
        paths = sorted(r["path"] for r in lock["fs_qty"] if f"main/{name}" in [w.split("@")[0] for w in r["in"].split()])
        record.append({"set": name, "host": TRIPLE, "paths": paths})
        code, tree, err = run("cargo", "tree", "--workspace", "--locked", "--target", TRIPLE, "-e", edges, "-i", "fs-qty", "--prefix", "none",
                              "--format", "{p}", *more)
        in_lock = {p for way in paths for p in way.split(" <- ")} - members
        say(3, f"the {name} set's ways to fs-qty lead through the same crates as `cargo tree -i fs-qty`",
            code == 0 and bool(paths) and ways(tree, members) == in_lock, clause="fs_qty_monitored", exit=code, ways=len(paths), cargo=sorted(ways(tree, members)),
            lock=sorted(in_lock), stderr=err[-300:])
    return record


def pins(lock, record):
    """Step 3: the foundations that no crate of FORL links yet, resolved at the same revision in a package of their own."""
    leaf = json.loads(pathlib.Path("evidence/BD-028/closure-C-3a08c11013/closure.json").read_text())
    admitted, arms = leaf["candidates"][0], leaf["manifests"][0]["arms"]
    say(3, "FrankenSim's revision is the one whose closure BD-028 built and tested on both kinds of host",
        lock["frankensim"] == admitted["fs_commit"] and not admitted["failing"], lock=lock["frankensim"], bd_028=admitted["fs_commit"])
    dev = arms["dev_pins"]
    runtime = sorted({c for arm in arms.values() for c in arm} - set(dev))
    at = f'{{ git = "{FRANKENSIM}", rev = "{admitted["fs_commit"]}", default-features = false }}'
    probe = WORK / "probe"
    (probe / "src").mkdir(parents=True)
    (probe / "src/lib.rs").write_text("")
    (probe / "Cargo.toml").write_text("\n".join([
        "[package]", 'name = "probe"', 'version = "0.0.0"', 'edition = "2024"', "[workspace]", "[dependencies]", 'asupersync = "=0.7.0"',
        *(f"{c} = {at}" for c in runtime), "[dev-dependencies]", *(f"{c} = {at}" for c in dev), ""]))
    code, out, err = run("cargo", "metadata", "--format-version", "1", "--manifest-path", probe / "Cargo.toml")
    say(3, "the pins that BD-028 tested resolve together", code == 0, exit=code, stderr=err[-400:])
    packages = json.loads(out)["packages"]
    came = {(p["source"] or "").rsplit("#", 1)[-1] for p in packages if p["name"].startswith("fs-")}
    have = {p["name"] for p in packages}
    say(3, "every pinned crate comes from that one revision, beside one asupersync",
        came == {admitted["fs_commit"]} and set(runtime + dev) <= have and sum(p["name"] == "asupersync" for p in packages) == 1,
        pins=runtime + dev, revisions=sorted(came))
    for name, edges in [("production", "normal,build"), ("dev", "normal,build,dev")]:
        code, tree, err = run("cargo", "tree", "--locked", "--target", TRIPLE, "-e", edges, "-i", "fs-qty", "--prefix", "none", "--format", "{p}",
                              "--manifest-path", probe / "Cargo.toml")
        through = sorted(ways(tree, {"probe", "fs-qty"}))
        say(3, f"the pins' {name} set has its ways to fs-qty on record", code == 0 and bool(through), exit=code, stderr=err[-300:])
        record.append({"set": f"pins-{name}", "host": TRIPLE, "through": through})


def preflight(lock):
    """Steps 4 and 5: the same tree gives the same bytes, and another lock is refused through the command."""
    again = WORK / "again.lock"
    check_deps("--write-lock", again)
    say(4, "a second writing gives the same bytes", again.read_bytes() == LOCK.read_bytes())
    if OTHER:
        same = pathlib.Path(OTHER).read_bytes() == LOCK.read_bytes()
        say(4, "the other host's candidate has the same bytes", same)
    else:
        print("step 4: the other host's candidate is not at hand (FORL_BD039_OTHER) and was not compared")
    code, said, err = check_deps("--lock", LOCK)
    say(5, "the admitted lock proceeds", code == 0 and "refusal" not in said, exit=code, stderr=err[-300:])
    changed = WORK / "changed.lock"
    text = LOCK.read_text()
    sums = [r["identity"] for r in lock["package"] if r["name"] == "asupersync"]
    changed.write_text(text.replace(sums[0], "sha256:" + "0" * 64))
    code, said, err = check_deps("--lock", changed)
    refusal = said.get("refusal", [{}])[0].get("refusal", {})
    say(5, "a changed checksum is refused 901, exit 8, by forl-runtime, and the line is named",
        code == 8 and refusal.get("code") == 901 and refusal.get("raised_by") == "forl-runtime"
        and any(f["crate"] == "asupersync" for f in said.get("finding", [])), control="planted", exit=code, refusal=refusal)
    code, said, err = check_deps("--int-as-001", "--int-record", OUT / "int_as_001.json")
    early = [f for f in said.get("finding", []) if f["rule"] == "INT-AS-001"]
    say(5, "a stored PASS is refused where cargo-deny's output is not there to bear it out", code == 8 and len(early) == 1,
        arm="INT-AS-001 candidate", control="planted", clause="one_asupersync", exit=code)


def main():
    policy, registry = toml("deny.toml"), toml("registries/crates.toml")
    bans(policy, registry)
    lock = candidate(policy, registry)
    record = fs_qty(lock, registry)
    pins(lock, record)
    write_lines("fs_qty_paths.jsonl", record)
    preflight(lock)


try:
    main()
except Exception:
    traceback.print_exc()
    sys.exit(9)
