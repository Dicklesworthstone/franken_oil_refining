#!/usr/bin/env python3
"""Generate the S0 refusal catalogue from its sole TOML authoring sources.

Python 3.11+ and the standard library suffice. Runtime Rust does not parse TOML,
read files or depend on serde. The bounded catalogue remains provisional.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

CLASSES = {
    "Law", "Evidence", "Authority", "Safety", "Integrity", "Inputs", "Rights",
    "Verification", "StudyLaw", "Commercial", "Substrate",
}
UNIT_FIXES = {
    "OpenReconCase", "FixBasisMap", "NarrowDomain", "RaiseWorkBudget", "Reanchor",
    "RerunOnAdmittedCatalogue", "UseAdmittedPin", "ObtainGrant", "AddMeasurement",
    "DeclareIntegralPeriod", "DeclarePrecedence", "ResolveEffectFirst",
    "RegisterStudy", "ObtainRights", "ReplanAfter",
    "AttachAdmissibleClaimOrRemoveDecisiveness", "ResolveOrAcknowledgeGap",
    "RunSimulation", "SourceBinaryInteraction", "UseAttestedOsEntropy",
}
PARAMETER_FIXES = {
    "SupplyInput": "field", "HumanAct": "act", "NarrowClaim": "class", "None": "why",
}
PHASES = {"WK0", "M0", "M1", "M2", "M2-PILOT", "M2-PUBLIC", "M3", "M4", "M5", "M6"}
DEFAULT_EXIT = {1: 3, 2: 3, 3: 7, 4: 7, 5: 8, 6: 8, 7: 3, 8: 3}
KEY = re.compile(r"[a-z][a-z0-9]*(?:_[a-z0-9]+)*\Z")
CRATE = re.compile(r"(?:forl-[a-z0-9]+(?:-[a-z0-9]+)*|xtask)\Z")
COMMAND = re.compile(r"[a-z0-9]+(-[a-z0-9]+)*")
CANONICAL_CODE = re.compile(r"FORL-REF-([0-9]{3})\Z")


def require(ok: bool, message: str) -> None:
    if not ok:
        raise ValueError(message)


def shape(value: object, required: set[str], optional: set[str], where: str) -> dict:
    require(isinstance(value, dict), f"{where}: expected a table")
    missing, extra = required - value.keys(), value.keys() - required - optional
    require(not missing and not extra, f"{where}: missing={sorted(missing)}, unknown={sorted(extra)}")
    return value


def text(value: object, where: str) -> str:
    require(isinstance(value, str) and bool(value), f"{where}: expected nonempty text")
    require(not any(ord(c) < 32 and c not in "\n\r\t" for c in value), f"{where}: control character")
    return value


def code(value: object, where: str) -> int:
    require(type(value) is int and 100 <= value <= 999, f"{where}: expected a three-digit code")
    return value


def exit_code(value: object, where: str) -> int:
    require(type(value) is int and 2 <= value <= 9, f"{where}: refusal exit must be 2..9, never 0 or 1")
    return value


def key(value: object, where: str) -> str:
    value = text(value, where)
    require(bool(KEY.fullmatch(value)), f"{where}: expected a snake_case key")
    return value


def raisers(value: object, where: str, owner: str | None = None) -> list[dict]:
    require(isinstance(value, list) and bool(value), f"{where}: expected a nonempty ordered raise-site list")
    seen = set()
    for index, item in enumerate(value):
        item = shape(item, {"crate", "phase"}, {"command"}, f"{where}[{index}]")
        crate = text(item["crate"], where)
        require(bool(CRATE.fullmatch(crate)), f"{where}: invalid crate {crate!r}")
        if "command" in item:
            # An xtask raiser narrowed to one command (forl-registry's Raiser.command); the catalogue keeps the crate.
            command = text(item["command"], where)
            require(crate == "xtask", f"{where}: only an xtask raiser names a command; {crate} has {command!r}")
            require(bool(COMMAND.fullmatch(command)), f"{where}: {command!r} is not a kebab-case command name")
        require(crate not in seen, f"{where}: duplicate crate {crate}")
        require(item["phase"] in PHASES, f"{where}: unknown first phase {item['phase']!r}")
        seen.add(crate)
    if owner is not None:
        require(value[0]["crate"] == owner, f"{where}: registry owner must be the first raise site")
    return value


def fix(value: object, where: str) -> dict:
    require(isinstance(value, dict), f"{where}: expected a typed fix table")
    kind = value.get("kind")
    require(isinstance(kind, str), f"{where}: missing fix kind")
    require(kind in UNIT_FIXES or kind in PARAMETER_FIXES, f"{where}: unknown fix kind {kind!r}")
    parameter = PARAMETER_FIXES.get(kind)
    shape(value, {"kind"} | ({parameter} if parameter else set()), set(), where)
    if parameter:
        argument = text(value[parameter], where)
        require(not re.search(r"\bclamp\b", argument, re.IGNORECASE), f"{where}: a fix cannot prescribe clamp")
    return value


def validate(catalogue: dict, compatibility: dict) -> tuple[list[dict], list[dict], list[dict], dict[int, list[dict]]]:
    shape(catalogue, {"schema_version", "provisional", "scope", "source", "refusal", "subcase"}, set(), "refusals.toml")
    shape(compatibility, {"schema_version", "provisional", "source", "alias", "tombstone"}, set(), "aliases.toml")
    for name, document in [("refusals.toml", catalogue), ("aliases.toml", compatibility)]:
        require(type(document["schema_version"]) is int and document["schema_version"] == 1, f"{name}: unsupported schema version")
        require(document["provisional"] is True, f"{name}: this generator supports the provisional implementation schema only")
        text(document["source"], f"{name}.source")
    text(catalogue["scope"], "refusals.toml.scope")
    for name, value in [
        ("refusal", catalogue["refusal"]), ("subcase", catalogue["subcase"]),
        ("alias", compatibility["alias"]), ("tombstone", compatibility["tombstone"]),
    ]:
        require(isinstance(value, list), f"{name}: expected an array of tables")
    rows, aliases, tombstones = catalogue["refusal"], compatibility["alias"], compatibility["tombstone"]
    require(bool(rows), "refusal: no rows")
    by_code, keys, by_subcase = {}, set(), {}
    for index, row in enumerate(rows):
        where = f"refusal[{index}]"
        shape(row, {"code", "key", "class", "exit", "owner", "raised_by", "status", "fix", "plan_text"}, {"exit_exception"}, where)
        number = code(row["code"], where)
        require(number not in by_code, f"{where}: duplicate code {number}")
        name = key(row["key"], where)
        require(name not in keys, f"{where}: duplicate key {name}")
        require(row["class"] in CLASSES, f"{where}: unknown refusal class")
        require(row["status"] in {"Active", "Proposed"}, f"{where}: tombstones and aliases are not emitting rows")
        result_exit = exit_code(row["exit"], where)
        if number // 100 in DEFAULT_EXIT and result_exit != DEFAULT_EXIT[number // 100]:
            require("exit_exception" in row, f"{where}: non-family exit needs an explicit plan exception")
        if "exit_exception" in row:
            text(row["exit_exception"], where)
        raisers(row["raised_by"], where, text(row["owner"], where))
        fix(row["fix"], where)
        text(row["plan_text"], where)
        by_code[number], by_subcase[number] = row, []
        keys.add(name)
    subcase_keys = {}
    for index, sub in enumerate(catalogue["subcase"]):
        where = f"subcase[{index}]"
        shape(sub, {"code", "key", "plan_text"}, {"raised_by", "exit", "fix", "exit_exception"}, where)
        number, name = code(sub["code"], where), key(sub["key"], where)
        require(number in by_code, f"{where}: unknown parent code {number}")
        require(name not in keys, f"{where}: duplicate global key {name}")
        if "raised_by" in sub:
            raisers(sub["raised_by"], where)
        if "exit" in sub:
            result_exit = exit_code(sub["exit"], where)
            if result_exit != by_code[number]["exit"]:
                require("exit_exception" in sub, f"{where}: subcase exit override needs a plan exception")
        if "exit_exception" in sub:
            text(sub["exit_exception"], where)
        if "fix" in sub:
            fix(sub["fix"], where)
        text(sub["plan_text"], where)
        keys.add(name)
        subcase_keys[name] = number
        by_subcase[number].append(sub)
    retired = set()
    for index, tombstone in enumerate(tombstones):
        where = f"tombstone[{index}]"
        shape(tombstone, {"code", "status", "reason"}, set(), where)
        number = code(tombstone["code"], where)
        require(number not in by_code and number not in retired, f"{where}: tombstone code reused")
        require(tombstone["status"] in {"Unassigned", "Reserved", "Retired"}, f"{where}: invalid tombstone status")
        text(tombstone["reason"], where)
        retired.add(number)
    sources = set()
    for index, alias in enumerate(aliases):
        where = f"alias[{index}]"
        shape(alias, {"source", "target", "plan_text"}, {"subcase"}, where)
        source, target = text(alias["source"], where), code(alias["target"], where)
        require(source == source.strip(), f"{where}: aliases are exact strings, not normalized text")
        require(source not in sources and source not in keys, f"{where}: duplicate or shadowing alias {source!r}")
        require(target in by_code, f"{where}: dangling alias target {target}")
        match = CANONICAL_CODE.fullmatch(source)
        if match:
            number = int(match.group(1))
            require(number not in by_code and number not in retired, f"{where}: alias reissues an active or tombstoned code")
        if "subcase" in alias:
            require(subcase_keys.get(key(alias["subcase"], where)) == target, f"{where}: alias subcase does not belong to target")
        text(alias["plan_text"], where)
        sources.add(source)
    return sorted(rows, key=lambda r: r["code"]), sorted(aliases, key=lambda r: r["source"]), sorted(tombstones, key=lambda r: r["code"]), by_subcase


def rust_string(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def rust_fix(value: dict) -> str:
    variant = "FixKind::" + value["kind"]
    parameter = PARAMETER_FIXES.get(value["kind"])
    return variant if parameter is None else f"{variant} {{ {parameter}: {rust_string(value[parameter])} }}"


def rust_raisers(value: list[dict]) -> str:
    return "&[" + ", ".join(rust_string(item["crate"]) for item in value) + "]"


def render(catalogue: dict, compatibility: dict, source_bytes: tuple[bytes, bytes]) -> str:
    rows, aliases, tombstones, subcases = validate(catalogue, compatibility)
    output = [
        "// @generated by scripts/registry/generate_refusals.py; do not edit.",
        "// Sole authoring sources: registries/refusals.toml and registries/aliases.toml.",
        "// Provisional bounded catalogue; assignments do not establish qualification.",
        "// refusals.toml sha256: " + hashlib.sha256(source_bytes[0]).hexdigest(),
        "// aliases.toml sha256: " + hashlib.sha256(source_bytes[1]).hexdigest(),
        "use crate::refusal::*;", "",
        "#[rustfmt::skip]",
        "pub(crate) fn generated_rows() -> Vec<RefusalRow> {", "    vec![",
    ]
    for row in rows:
        output.extend([
            "        RefusalRow {",
            f"            code: {row['code']}, key: {rust_string(row['key'])},",
            f"            class: RefusalClass::{row['class']}, exit: {row['exit']},",
            f"            owner: {rust_string(row['owner'])},",
            f"            raised_by: {rust_raisers(row['raised_by'])},",
            f"            status: RowStatus::{row['status']},",
            f"            fix: {rust_fix(row['fix'])},",
            "            subcases: vec![",
        ])
        for sub in sorted(subcases[row["code"]], key=lambda r: r["key"]):
            sites = f"Some({rust_raisers(sub['raised_by'])})" if "raised_by" in sub else "None"
            status = f"Some({sub['exit']})" if "exit" in sub else "None"
            remedy = f"Some({rust_fix(sub['fix'])})" if "fix" in sub else "None"
            output.extend([
                "                RefusalSubcase {",
                f"                    key: {rust_string(sub['key'])},",
                f"                    raised_by: {sites}, exit: {status},",
                f"                    fix: {remedy},",
                "                },",
            ])
        output.extend([
            "            ],",
            f"            plan_text: {rust_string(row['plan_text'])},",
            "        },",
        ])
    output.extend([
        "    ]", "}", "",
        "#[rustfmt::skip]",
        "pub(crate) fn generated_aliases() -> Vec<RefusalAlias> {", "    vec![",
    ])
    for alias in aliases:
        sub = f"Some({rust_string(alias['subcase'])})" if "subcase" in alias else "None"
        output.append(f"        RefusalAlias {{ source: {rust_string(alias['source'])}, target: {alias['target']}, subcase: {sub} }},")
    output.extend([
        "    ]", "}", "",
        "#[rustfmt::skip]",
        "pub(crate) fn generated_tombstones() -> Vec<RefusalTombstone> {", "    vec![",
    ])
    for tombstone in tombstones:
        output.append(f"        RefusalTombstone {{ code: {tombstone['code']}, status: RowStatus::{tombstone['status']}, reason: {rust_string(tombstone['reason'])} }},")
    output.extend(["    ]", "}", ""])
    return "\n".join(output)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--check", action="store_true", help="verify the committed generated Rust without writing")
    args = parser.parse_args(argv)
    try:
        paths = [args.root / "registries/refusals.toml", args.root / "registries/aliases.toml"]
        original = tuple(path.read_bytes() for path in paths)
        documents = [tomllib.loads(data.decode("utf-8")) for data in original]
        generated = render(documents[0], documents[1], original)
        target = args.root / "crates/forl-types/src/refusal_catalogue_generated.rs"
        if args.check:
            if not target.exists() or target.read_text(encoding="utf-8") != generated:
                print(f"{target}: generated catalogue is stale; run {Path(__file__).name}", file=sys.stderr)
                return 8
        else:
            temporary = target.with_suffix(".rs.tmp")
            temporary.write_text(generated, encoding="utf-8", newline="\n")
            temporary.replace(target)
        print(f"refusal catalogue: {len(documents[0]['refusal'])} rows, "
              f"{len(documents[0]['subcase'])} subcases, {len(documents[1]['alias'])} aliases, "
              f"{len(documents[1]['tombstone'])} tombstones")
        return 0
    except OSError as error:
        print(f"refusal catalogue input/output error: {error}", file=sys.stderr)
        return 5
    except (ValueError, TypeError, UnicodeError) as error:
        print(f"refusal catalogue rejected: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
