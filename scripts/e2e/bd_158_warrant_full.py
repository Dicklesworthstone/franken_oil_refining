"""The steps of bd_158_warrant_full.sh, which describes them. Argument: this bead's folder of evidence; the others lie beside it."""
import datetime
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import traceback

OUT = pathlib.Path(sys.argv[1]).resolve()
ALL = OUT.parent
TARGET = os.environ.get("CARGO_TARGET_DIR", f"{os.getcwd()}/target")
PARTS = {
    "BD-081": "bd_081_a2_token_single_use.sh",
    "BD-158.1": "bd_158_1_gym_lane.sh",
    "BD-158.2": "bd_158_2_probe_guard.sh",
    "BD-158.3": "bd_158_3_obligation_queue.sh",
    "BD-158.4": "bd_158_4_caller_projection.sh",
}
TYPES = ("gym_approval gym_check_receipt gym_release gym_mandate sim_principal authority_class sim_principal_id season_id seat_spec decision_card"
         " agent_move move_receipt handoff standing_order").split()
SCAN = "no_function_leads_from_a_season_to_authority"
TABLE = f"""
forl-warrant/full bd_158 a_day_goes_through_every_part_in_both_lanes crate_graph_no_warrant_gymcontract_edge
forl-warrant/full bd_158_1 gym_intent_real_path_309 real_intent_gym_path_309
forl-vv/vv-m1 --doc inv_war_3 {" ".join(f"inv_war_3::{name}" for name in TYPES)}
forl-vv/vv-m1 bd_158_season a_card_of_a_season_leaves_its_record_in_the_real_log
xtask bd_158_authority {SCAN} a_planted_way_is_found_and_an_honest_one_is_not
"""
# What is planted at the end of forl-warrant's types, and whether the conversion of a `GymApproval` and the scan of the workspace then fail.
PLANTED = {
    "a proof from an approval": ("""
impl From<GymApproval> for AuthorityProof {
    fn from(_: GymApproval) -> Self {
        todo!()
    }
}
""", True),
    "an intent from an approval": ("""
impl From<GymApproval> for EffectIntent {
    fn from(_: GymApproval) -> Self {
        todo!()
    }
}
""", True),
    "a function of its own": ("""
impl AuthorityProof {
    pub fn of_a_season(_: &GymApproval) -> Option<Self> {
        None
    }
}
""", False),
}


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def stop(step, said):
    print(f"bd_158: step {step}: {said}", file=sys.stderr)
    sys.exit(step)


def run(*args, where=".", **env):
    return subprocess.run([str(a) for a in args], cwd=where, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                          check=False, env={**os.environ, **env})


def b3(path):
    return subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, check=True, text=True).stdout.strip()


def lines(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def planted(cores, log):
    """Step 4. Gives back what each planted way did, by its name."""
    found = []
    with tempfile.TemporaryDirectory(dir=TARGET) as scratch:
        tree = pathlib.Path(scratch) / "tree"
        away = shutil.ignore_patterns("target", ".git", ".beads", ".mor", "evidence", "planning", "web", "forecasts", "__pycache__")
        shutil.copytree(".", tree, ignore=away, symlinks=True)
        types = tree / "crates/forl-warrant/src/types.rs"
        honest = types.read_text()
        cargo = ("cargo", "test", "--locked", "-j", cores)
        # Cargo names what it builds by the path inside the workspace. In one folder with the real tree, each would be given the other's programs.
        own = {"CARGO_TARGET_DIR": str(pathlib.Path(scratch) / "target")}
        for name, (text, converts) in {"nothing": ("", False), **PLANTED}.items():
            types.write_text(honest + text)
            doc = run(*cargo, "-p", "forl-vv", "--features", "vv-m1", "--doc", "inv_war_3::gym_approval", where=tree, **own)
            scan = run(*cargo, "-p", "xtask", "--test", "bd_158_authority", where=tree, **own)
            # A planted way makes code compile that must not. Whatever else makes these tests fail is no answer.
            seen = {
                "conversion": doc.stdout.count("Test compiled successfully, but it's marked `compile_fail`."),
                "scan": bool(re.search(rf"^test {SCAN} \.\.\. FAILED$", scan.stdout, re.M)),
                "exits": [doc.returncode, scan.returncode],
            }
            wanted = {"conversion": int(converts), "scan": bool(text), "exits": [101 if converts else 0, 101 if text else 0]}
            found.append({"planted": name, "holds": seen == wanted, **seen})
            log.append(f"# planted: {name}\n{doc.stdout}{scan.stdout}".replace(str(tree), "."))
            print(f"step 4: planted: {name}: {'as it must be' if seen == wanted else f'wanted {wanted}, seen {seen}'}", flush=True)
    return found


def main():
    began = now()
    for name in ("FORL_JOB_CORES", "FORL_JOB_MEM_GB", "FORL_JOB_WALL_MIN"):
        if not os.environ.get(name):
            stop(2, f"919: the job budget is undeclared ({name} unset); refusing (§72.2 rule 8)")
    revision = os.environ.get("FORL_SOURCE_COMMIT") or run("git", "rev-parse", "HEAD").stdout.strip()
    if not re.fullmatch("[0-9a-f]{40}", revision):
        stop(2, f"{revision!r} is no commit; name it in FORL_SOURCE_COMMIT")
    os.environ["FORL_SOURCE_COMMIT"] = revision
    triple = re.search(r"^host: (.*)$", run("rustc", "-vV").stdout, re.M)[1]
    mine, inputs = OUT / triple, {}

    for bead, script in PARTS.items():
        done = run("bash", f"scripts/e2e/{script}", ALL / bead)
        print(done.stdout, end="", flush=True)
        manifest = ALL / bead / triple / "manifest.txt"
        rows = lines(manifest.with_name("e2e.jsonl")) if done.returncode == 0 else []
        if not rows or any(row["revision"] != revision or row["bead"] != bead or row["exit"] for row in rows):
            stop(2, f"{script} does not hold on {revision}: exit {done.returncode}")
        inputs[f"{bead}/{triple}/manifest.txt"] = b3(manifest)
    print(f"step 2: BD-081 and the {len(PARTS) - 1} parts hold")

    named = subprocess.run([sys.executable, "-I", "scripts/e2e/named_tests.py", "BD-158", "bd_158_warrant_full", str(OUT)],
                           input=TABLE, text=True, check=False)
    if named.returncode:
        stop(3, f"see {mine / 'tests.txt'}")
    said = []
    ways = planted(os.environ["FORL_JOB_CORES"], said)
    (mine / "planted.txt").write_text("\n".join(said))
    (mine / "planted.jsonl").write_text("".join(json.dumps(way) + "\n" for way in ways))
    if not all(way["holds"] for way in ways):
        stop(4, f"see {mine / 'planted.txt'}")

    gate = re.search(r'id = "G-WAR-01"\n(?:[^\[\n].*\n)*?predicate_digest = "([0-9a-f]{64})"', pathlib.Path("registries/gates.toml").read_text())
    channel = re.search(r'^channel = "(.*)"$', pathlib.Path("rust-toolchain.toml").read_text(), re.M)
    inputs |= {f"BD-158/{triple}/{name}": b3(mine / name) for name in ("manifest.txt", "planted.jsonl")}
    record = mine / "run_g_war_01_m1.json"
    record.write_text(json.dumps({
        "schema": "forl.gate_run_ref.v1", "kind": "gate_run_ref", "gate": "G-WAR-01", "arm": "M1", "predicate_digest": gate[1], "verdict": "Pass",
        # Nothing here is drawn by chance: an honest tree passes, and one with a planted way does not.
        "clauses": {"no_type_of_a_season_converts": True, "neither_crate_knows_the_other": True, "each_universe_refuses_the_other_309": True,
                    "each_planted_way_fails": True, "parts_and_bd_081_hold": True},
        "revision": revision, "scope": {"workspace_manifest": b3("Cargo.toml"), "lockfile": b3("Cargo.lock")},
        "configuration": {"features": ["forl-warrant/full", "forl-vv/vv-m1"], "host": triple, "toolchain": channel[1]},
        "inputs": inputs, "window": {"started_utc": began, "finished_utc": now()}}, sort_keys=True) + "\n")
    with tempfile.TemporaryDirectory(dir=TARGET) as scratch:
        before = pathlib.Path("registries/gate_runs.toml").read_text()
        runs = pathlib.Path(scratch) / "gate_runs.toml"
        runs.write_text(before)
        taken = run("cargo", "run", "-q", "--locked", "-j", os.environ["FORL_JOB_CORES"], "-p", "xtask", "--features", "vv", "--", "check-forl-claims",
                    "--runs", runs, "--import", f"{record}={b3(record)}")
        after = runs.read_text()
        if taken.returncode or not after.startswith(before) or after == before:
            record.unlink()
            stop(5, f"the register does not take the record: {taken.stdout}")
    print(f"step 5: G-WAR-01:M1 reads Pass on {triple}, and the register of gate runs takes the record")


if __name__ == "__main__":
    try:
        main()
    except Exception:
        traceback.print_exc()
        sys.exit(9)
