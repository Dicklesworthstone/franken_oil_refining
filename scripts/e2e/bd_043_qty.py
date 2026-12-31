"""The steps of bd_043_qty.sh, which describes them. Arguments: the host triple, the commit and the number of cores."""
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

TRIPLE, REVISION, CORES = sys.argv[1:]
HOSTS = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"]
ALL = pathlib.Path(os.environ.get("FORL_BD043_OUT", "evidence/BD-043"))
OUT = ALL / TRIPLE
RECORD = "run_g_sub_resolve_qty.json"
MADE = ["tests.txt", "cases.jsonl", "golden_digests.txt", "gate.jsonl"]
CLOSURE = pathlib.Path(os.environ.get("FORL_BD281_OUT", "evidence/BD-281")) / "selected_closure.json"
TARGET = os.environ.get("CARGO_TARGET_DIR", f"{os.getcwd()}/target")
PARTS = {
    "bd_043_1": ("scripts/e2e/bd_043_1_qty_core.sh", "FORL_BD0431_OUT", "evidence/BD-043.1"),
    "bd_043_2": ("scripts/e2e/bd_043_2_volume_bases.sh", "FORL_BD0432_OUT", "evidence/BD-043.2"),
    "bd_043_3": ("scripts/e2e/bd_043_3_amounts_money.sh", "FORL_BD0433_OUT", "evidence/BD-043.3"),
}
# What the bead's test plan asks for, and what shows it: a test as PROGRAM::NAME, a documentation test as doc::ITEM, a step of
# a part's script as PART.sh::STEP, and a case of `controls` as arm::CASE. That the digests of two hosts are alike is a clause of
# the arm itself, because one host cannot show it.
CASES = {
    "w_qty_1_gravity_non_additive_29_38_api": ["bd_043::w_qty_1_api_gravity_non_additive_blends_via_sg"],
    "api60_tagged_non_additive_from_sg": ["bd_043_1::a_non_additive_property_blends_by_its_own_card_alone"],
    "w_qty_2_tov_to_nsv_98008_09_with_rounding_event_pair": [
        "bd_043::w_qty_2_and_bd_044_volume_stages_vcf_and_custody_gate",
        "bd_043::a_ticket_rounds_each_volume_once_and_its_invoice_is_exact_until_the_cent"],
    "w_qty_3_air_vacuum_ratio_1_00126": ["bd_043::w_qty_3_mass_in_air_to_vacuum_and_basis_isolation"],
    "w_qty_4_i64_cumulative_overflows_2625_days_i128_does_not": [
        "bd_043_3::the_hydrogen_ledger_runs_thirty_years_and_a_64_bit_one_does_not"],
    "w_qty_5_rounding_order_0_vs_1_cent": ["bd_043_3::w_qty_5_rounding_order_0_vs_1_cent"],
    "prop_random_basis_pair_any_arithmetic_refuses_105": ["bd_043::whatever_takes_two_amounts_refuses_two_bases"],
    "prop_same_basis_add_is_exact": ["bd_043_3::same_basis_amounts_add_exactly"],
    "contradictory_stage_temp_not_constructible": ["doc::VolumeStage"],
    "contradictory_stage_decode_refuses_105": ["bd_043_2::a_contradictory_stage_does_not_decode"],
    "nsv_as_gross_operand_refuses_105": ["bd_043_2::a_stage_moves_forward_and_only_by_its_own_step"],
    "gsv_to_gsv_vcf_twice_refuses_105": ["bd_043_2::a_stage_moves_forward_and_only_by_its_own_step"],
    "turbine_coriolis_nsv_reconcile_no_unit_conversion_keeps_bias_correlation": [
        "bd_043_2::a_turbine_and_a_coriolis_settle_one_volume_by_their_errors", "bd_043_2::a_shared_bias_does_not_average_out"],
    "basis_carrying_meter_fails_turbine_coriolis_case": ["bd_043_2::a_basis_that_carries_the_meter_fails_the_case"],
    "permitted_bsd_capacity_one_encoding_across_fields": ["bd_043_2::a_permitted_stream_day_capacity_has_one_encoding"],
    "demonstrated_status_without_window_refuses": ["bd_043::a_demonstrated_capacity_needs_its_window"],
    "non_additive_without_card_refuses_113": ["bd_043_1::a_non_additive_property_blends_by_its_own_card_alone"],
    "additivity_refuse_always_refuses": ["bd_043_1::a_non_additive_property_blends_by_its_own_card_alone"],
    "step_delta_checked_widening_overflow_refuses_102": ["bd_043_3::step_delta_checked_widening_overflow_refuses_102"],
    "money_minor_units_rational_price_exact": ["bd_043_3::money_minor_units_rational_price_exact"],
    "rounding_only_at_declared_point_writes_event_with_residual": [
        "bd_043_3::rounding_only_at_declared_point_writes_event_with_residual", "doc::RoundingRule"],
    "mass_air_vacuum_never_mix_refuses_105": ["bd_043_2::a_mass_in_air_and_one_in_vacuum_never_mix"],
    "units_toml_and_examples_regenerate_identically": ["bd_043_1::the_registry_and_the_contract_show_the_table", "bd_043_1.sh::4"],
    "hand_edited_units_toml_fails": ["bd_043_1.sh::5"],
    "l4_only_forl_qty_imports_fs_qty": ["bd_023::confinement_table_complete", "bd_023::fs_qty_confinement_honest"],
    "fs_boundary_round_trip_temperature_pressure_density_molar_mass": [
        "bd_043_1::quantities_cross_to_frankensim_and_back", "bd_043_1::a_basis_does_not_cross"],
    "fs_qty_path_outside_forl_qty_fails_lint": [
        "bd_023::fs_qty_path_planted", "bd_023_scan::a_path_into_fs_qty_is_found_however_it_is_written"],
    "fs_qty_in_second_cargo_toml_fails_lint": ["bd_023::fs_qty_confinement_planted", "bd_023::dev_only_fs_qty_planted"],
    "failure_frequency_is_not_probability": ["bd_043_3::failure_frequency_is_not_probability", "doc::Probability"],
    "integrated_hazard_fx_edr_10_known_answer": ["bd_043_3::integrated_hazard_fx_edr_10_known_answer"],
    "no_conversion_without_horizon": ["doc::Probability", "bd_043_3::a_hazard_states_its_horizon_and_what_is_at_risk"],
    "hhv_plus_lhv_refuses_105": ["bd_043_2::higher_and_lower_heating_values_never_mix"],
    "ringal_amount_exact_i128": ["bd_043_3::ringal_amount_exact_i128"],
    "l6_planted_bare_f64_money_signature_fails": ["bd_043_l6::l6_planted_bare_f64_money_and_inventory_fail_and_honest_passes"],
    "l6_planted_bare_f64_inventory_param_fails": ["bd_043_l6::l6_planted_bare_f64_money_and_inventory_fail_and_honest_passes"],
    "l6_honest_workspace_passes": ["bd_043_3.sh::4", "bd_043_l6::check_claims_exits_69_7_and_live_workspace_is_clean"],
    "qty_arm_gate_run_ref_per_isa_scoped_to_selected_closure": ["arm::both hosts", "arm::other digests", "arm::a second importer"],
    "qty_arm_missing_isa_reads_pending": ["arm::one host", "arm::no direct path", "arm::a run that broke off"],
    "l6_exit_codes": ["bd_043_l6::check_claims_exits_69_7_and_live_workspace_is_clean"],
}
CROSSING = "fs_boundary_round_trip_temperature_pressure_density_molar_mass"
CONFINED, CROSSES, SHOWN, ALIKE = "only_forl_qty_reaches_fs_qty", "fs_boundary_round_trips", "every_case_passed", "same_digests"


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def scrub(text):
    return text.replace(TARGET, "$CARGO_TARGET_DIR").replace(os.getcwd(), ".")


def lines(path):
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def write(path, *rows):
    path.write_text("".join(json.dumps(r, sort_keys=True) + "\n" for r in rows), encoding="utf-8")


def stop(step, said):
    print(f"bd_043: step {step}: {said}", file=sys.stderr)
    sys.exit(step)


def cargo(*args):
    done = subprocess.run(["cargo", *args], stdin=subprocess.DEVNULL, capture_output=True, text=True)
    return done.returncode, done.stdout, done.stderr


def xtask(*args):
    return cargo("run", "-q", "--locked", "-j", CORES, "-p", "xtask", "--features", "vv", "--", *map(str, args))


def digests(*paths):
    code, out, err = xtask("digest", *paths)
    if code != 0:
        raise RuntimeError(err)
    return [line.split()[0] for line in out.splitlines()]


def folder(part):
    _, variable, default = PARTS[part]
    return pathlib.Path(os.environ.get(variable, default)) / TRIPLE


def plain(digest):
    return digest.removeprefix("blake3:")


def parts():
    """Step 2: the steps of the three parts that held, such as `bd_043_1.sh::5`."""
    held = set()
    for name, (script, _, _) in PARTS.items():
        code = subprocess.run(["bash", script], stdin=subprocess.DEVNULL).returncode
        if code != 0:
            stop(2, f"{script} failed at its step {code}")
        rows = lines(folder(name) / "e2e.jsonl")
        failed = {r["step"] for r in rows if r["verdict"] != "pass"}
        held |= {f"{name}.sh::{r['step']}" for r in rows if r["step"] not in failed}
    gold = [f"{name} {line}\n" for name in PARTS for line in (folder(name) / "golden_digests.txt").read_text().splitlines()]
    (OUT / "golden_digests.txt").write_text("".join(gold), encoding="utf-8")
    return held


def tests():
    """The tests that ran and passed. If one failed, none counts."""
    passed, log = set(), []
    for args in (["-p", "forl-qty"], ["-p", "xtask", "--test", "bd_023", "--test", "bd_023_scan", "--test", "bd_043_l6"]):
        command = ["test", "--locked", "--no-fail-fast", "-j", CORES, *args]
        done = subprocess.run(["cargo", *command], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        log.append(f"# command: cargo {' '.join(command)}\n# revision: {REVISION}; host: {TRIPLE}; exit {done.returncode}\n{done.stdout}")
        program = ""
        for line in done.stdout.splitlines():
            if there := re.match(r"\s+Running (?:\S*/)?(\w+)\.rs ", line):
                program = there[1]
            elif there := re.match(r"test (\w+) \.\.\. ok$", line):
                passed.add(f"{program}::{there[1]}")
            elif there := re.match(r"test \S+ - (?:\w+::)*(\w+) \(line \d+\).* \.\.\. ok$", line):
                passed.add(f"doc::{there[1]}")
        if done.returncode != 0:
            passed.clear()
            break
    (OUT / "tests.txt").write_text(scrub("\n".join(log)), encoding="utf-8")
    return passed


def judge(hosts, closure):
    """The clauses and the verdict of each host, from its record's rows and its digests. A pass takes both hosts, each with a
    record that says at its end that every step held."""
    both = len(hosts) == len(HOSTS)
    ready = both and (closure["path"], closure["verdict"]) == ("direct", "Pass") and all(r[-1]["kind"] == "complete" for r, _ in hosts.values())
    alike = len({gold for _, gold in hosts.values()}) == 1 if both else None
    found = {name: {r["clause"]: r["holds"] for r in rows if r["kind"] == "clause"} | {ALIKE: alike} for name, (rows, _) in hosts.items()}
    every = ready and all(holds is True for clauses in found.values() for holds in clauses.values())
    return {name: (c, "Fail" if False in c.values() else "Pass" if every else "Pending") for name, c in found.items()}


def controls():
    """What the rule says of planted hosts, by the name of the case."""
    one, two = HOSTS

    def host(holds=True, gold=b"same"):
        clauses = [{"kind": "clause", "clause": clause, "holds": shown} for clause, shown in ((CONFINED, holds), (SHOWN, True))]
        return [*clauses, {"kind": "complete"}], gold

    def verdicts(second, closure=("direct", "Pass")):
        hosts = {one: host()} | ({two: second} if second else {})
        return [v for _, v in judge(hosts, dict(zip(("path", "verdict"), closure))).values()]

    return {
        "one host": verdicts(None) == ["Pending"],
        "both hosts": verdicts(host()) == ["Pass", "Pass"],
        "no direct path": verdicts(host(), ("open", "Pending")) == ["Pending", "Pending"],
        "other digests": verdicts(host(gold=b"other")) == ["Fail", "Fail"],
        "a second importer": verdicts(host(holds=False)) == ["Pending", "Fail"],
        "a run that broke off": verdicts((host()[0][:2], b"same")) == ["Pending", "Pending"],
    }


def records(there, hosts, closure, of_closure):
    """Writes the arm's record of each host below `there`, where its files are, and gives back the verdicts."""
    row = re.search(r'id = "G-SUB-RESOLVE"\n(?:[^\[\n].*\n)*?predicate_digest = "([0-9a-f]{64})"', pathlib.Path("registries/gates.toml").read_text())
    channel = re.search(r'^channel = "(.*)"$', pathlib.Path("rust-toolchain.toml").read_text(), re.M)
    judged = judge(hosts, closure)
    for name, (clauses, verdict) in judged.items():
        rows, files = hosts[name][0], ["gate.jsonl", "cases.jsonl", "golden_digests.txt"]
        write(there / name / RECORD, {
            "schema": "forl.gate_run_ref.v1", "kind": "gate_run_ref", "gate": "G-SUB-RESOLVE", "arm": "qty",
            "predicate_digest": row[1], "verdict": verdict, "clauses": clauses, "revision": REVISION,
            "scope": {"path": closure["path"], "selected_closure": of_closure, "stack_lock": closure["stack_lock"]},
            "configuration": {"features": "default", "host": name, "toolchain": channel[1]},
            "inputs": dict(zip(files, digests(*(there / name / f for f in files)))),
            "window": {"started_utc": rows[0]["ts_utc"], "finished_utc": rows[-1]["ts_utc"]}})
    return {name: verdict for name, (_, verdict) in judged.items()}


def selected():
    """BD-281's closure for this tree's stack lock, and its digest."""
    if not CLOSURE.is_file():
        stop(2, f"there is no {CLOSURE}")
    closure = json.loads(CLOSURE.read_text())
    if closure["path"] != "direct":
        stop(2, f"{CLOSURE} selects the path {closure['path']}, and the tests here are for the direct one")
    lock, of_closure = digests("franken-stack.lock", CLOSURE)
    if plain(closure["stack_lock"]) != plain(lock):
        stop(2, f"{CLOSURE} was selected for another franken-stack.lock")
    return closure, of_closure


def others(of_closure):
    """The other host's rows and digests, if its folder is here."""
    found = {}
    for name in HOSTS:
        gate = ALL / name / "gate.jsonl"
        if name != TRIPLE and gate.is_file():
            rows = lines(gate)
            if (rows[0]["host"], rows[0]["revision"], rows[0]["closure"]) != (name, REVISION, of_closure):
                stop(4, f"{gate} is about another host, commit or selected closure")
            found[name] = rows, (ALL / name / "golden_digests.txt").read_bytes()
    return found


def main():
    started = now()
    closure, of_closure = selected()
    rule = controls()
    if not all(rule.values()):
        stop(4, f"the rule of the arm is wrong: {rule}")
    OUT.mkdir(parents=True, exist_ok=True)
    for old in MADE + [RECORD, "digests.txt"]:
        (OUT / old).unlink(missing_ok=True)
    passed = parts() | {f"arm::{case}" for case in rule}
    print("step 2: the three parts hold")
    passed |= tests()
    held = {case: all(t in passed for t in shown) for case, shown in CASES.items()}
    write(OUT / "cases.jsonl", *({"case": c, "holds": held[c], "shown_by": CASES[c]} for c in CASES))
    clauses = {CONFINED: "bd_043_1.sh::6" in passed, CROSSES: held[CROSSING], SHOWN: all(held.values())}
    rows = [{"kind": "preflight", "host": TRIPLE, "revision": REVISION, "stack": closure["stack_lock"], "closure": of_closure, "ts_utc": started}]
    rows += [{"kind": "clause", "clause": c, "holds": h, "ts_utc": now()} for c, h in clauses.items()]
    write(OUT / "gate.jsonl", *rows)
    gold = (OUT / "golden_digests.txt").read_bytes()
    hosts = {TRIPLE: (rows, gold)} | others(of_closure)
    missing = [case for case, holds in held.items() if not holds]
    if missing or not all(clauses.values()):
        records(ALL, hosts, closure, of_closure)
        stop(3, f"not shown: {missing or clauses} (see {OUT / 'tests.txt'})")
    print(f"step 3: each of the {len(CASES)} cases was run and passed")

    # The last row goes into the evidence only once the registry has taken the records of a copy that has it.
    with tempfile.TemporaryDirectory(dir=TARGET) as scratch:
        there = pathlib.Path(scratch)
        hosts[TRIPLE] = [*rows, {"kind": "complete", "ts_utc": now()}], gold
        for name in hosts:
            (there / name).mkdir()
            for file in ("gate.jsonl", "cases.jsonl", "golden_digests.txt"):
                shutil.copyfile(ALL / name / file, there / name / file)
        write(there / TRIPLE / "gate.jsonl", *hosts[TRIPLE][0])
        verdicts = records(there, hosts, closure, of_closure)
        mine = verdicts[TRIPLE]
        if mine == "Fail":
            stop(4, "the two hosts have different digests")
        print(f"step 4: G-SUB-RESOLVE:qty reads {mine} on {len(hosts)} of {len(HOSTS)} hosts")
        runs = shutil.copyfile("registries/gate_runs.toml", there / "gate_runs.toml")
        made = [there / name / RECORD for name in hosts]
        named = [word for record, digest in zip(made, digests(*made)) for word in ("--import", f"{record}={digest}")]
        code, out, err = xtask("check-forl-claims", "--runs", runs, *named)
        if code != 0:
            stop(5, f"the records are refused: {out}{err}")
        shutil.copyfile(there / TRIPLE / "gate.jsonl", OUT / "gate.jsonl")
        for name in hosts:
            shutil.copyfile(there / name / RECORD, ALL / name / RECORD)
    print("step 5: the registry of gate runs takes the records")
    made = [OUT / f for f in MADE] + [folder(p) / "digests.txt" for p in PARTS] + [CLOSURE, "franken-stack.lock", "Cargo.lock"]
    text = "".join(f"{d}  {p}\n" for d, p in zip(digests(*made), made))
    (OUT / "digests.txt").write_text(scrub(text), encoding="utf-8")
    print(f"bd_043: every step holds on {TRIPLE}; evidence in {OUT}")


if __name__ == "__main__":
    try:
        main()
    except Exception:
        traceback.print_exc()
        sys.exit(9)
