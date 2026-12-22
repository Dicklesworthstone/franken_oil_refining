#!/usr/bin/env bash
# RC-02 end to end: do the workspace lints pass on a clean clone of one commit?
#
#   rc_02_workspace_lints.sh --part registries --work DIR [--commit SHA] [--from REPOSITORY] [--jobs N] [--out DIR]
#
# Runs on a dsr build host or an rch worker, with that host's cargo environment already set. DIR must not hold a clone
# yet; the script deletes nothing. Part `registries` (RC-02.1) runs the registry, contract, dependency and refusal lints,
# the seven xtask test targets that hold them, and a planted crate without a contract. RC-02.2 adds the part for clippy
# and formatting.
# `lint refusals` may list only the sites in rc_02_raisers_for_ruling.json, which wait for the owner's ruling (RC-08).
# Prints one JSON line per lint or test, also kept in OUT/lints.jsonl. Exit: 0 all pass | 8 a failure | 9 usage or setup.
set -uo pipefail
HERE=$(cd "$(dirname "$0")/../.." && pwd) || exit 9
FROM=$HERE COMMIT="" WORK="" JOBS=4 PART="" OUT=""
while [ $# -gt 0 ]; do
  case "$1" in
    --part) PART=$2 ;; --work) WORK=$2 ;; --commit) COMMIT=$2 ;; --from) FROM=$2 ;; --jobs) JOBS=$2 ;; --out) OUT=$2 ;;
    *) echo "unknown argument $1" >&2; exit 9 ;;
  esac
  shift 2
done
[ "$PART" = registries ] || { echo "--part must be registries" >&2; exit 9; }
[ -n "$WORK" ] || { echo "--work is required" >&2; exit 9; }
[ -n "$COMMIT" ] || COMMIT=$(git -C "$FROM" rev-parse HEAD) || exit 9
[ -n "$OUT" ] || OUT=$HERE/evidence/RC-02.1
CLONE=$WORK/clone LOGS=$WORK/logs
[ ! -e "$CLONE" ] || { echo "$CLONE exists" >&2; exit 9; }
mkdir -p "$LOGS" "$OUT" || exit 9
git clone -q --no-hardlinks "$FROM" "$CLONE" && git -C "$CLONE" checkout -q --detach "$COMMIT" || exit 9
cd "$CLONE" || exit 9
export FORL_SOURCE_COMMIT=$COMMIT
cargo build --locked -q -p xtask -j "$JOBS" > "$LOGS/build.log" 2>&1 || { tail -5 "$LOGS/build.log" >&2; exit 9; }
TARGETS=(bd_021 bd_023 bd_024 bd_027 bd_030_tombstone bd_031 bd_032)
cargo test --locked -q -p xtask --no-run -j "$JOBS" "${TARGETS[@]/#/--test=}" > "$LOGS/build_tests.log" 2>&1 \
  || { tail -5 "$LOGS/build_tests.log" >&2; exit 9; }

run() {  # name, command...: keep the output and the exit code
  local name=$1; shift
  "$@" > "$LOGS/$name.out" 2> "$LOGS/$name.err"
  echo $? > "$LOGS/$name.rc"
}
X=(cargo run --locked -q -p xtask --)
run lint_check-scope "${X[@]}" check-scope &
run lint_registries_M0 "${X[@]}" lint registries --installed M0 &
run lint_check-deps "${X[@]}" check-deps &
run lint_deps "${X[@]}" lint deps &
run lint_refusals "${X[@]}" lint refusals &
for t in "${TARGETS[@]}"; do run "test_$t" cargo test --locked -q -p xtask --test "$t" & done
# Planted: a crate directory without a contract is named.
PLANT=$WORK/planted
mkdir -p "$PLANT/crates/forl-planted/src"
printf '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n' > "$PLANT/Cargo.toml"
printf '[package]\nname = "forl-planted"\nversion = "0.0.0"\nedition = "2024"\n' > "$PLANT/crates/forl-planted/Cargo.toml"
printf '#![forbid(unsafe_code)]\n' > "$PLANT/crates/forl-planted/src/lib.rs"
run planted_no_contract "${X[@]}" check-scope --root "$PLANT" &
wait

python3 -I - "$LOGS" "$OUT/lints.jsonl" "$COMMIT" scripts/e2e/rc_02_raisers_for_ruling.json <<'PY'
import datetime, json, pathlib, platform, re, sys

logs, out, commit, ruling = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4]
waiting = {(r["file"], r["type"], r["code"]) for r in json.load(open(ruling, encoding="utf-8"))["raisers"]}
SITE = re.compile(r"^(\w+) states no raiser, .* is not a registered raiser of ([\w/]+) \(")
rows, bad = [], 0
for rc in sorted(logs.glob("*.rc")):
    name, code = rc.stem, int(rc.read_text())
    text = (logs / f"{name}.out").read_text(encoding="utf-8", errors="replace")
    errors = (logs / f"{name}.err").read_text(encoding="utf-8", errors="replace")
    ok, detail, findings = code == 0, "", None
    if name == "lint_refusals":
        report = json.loads(text[text.index("{"):])
        sites = set()
        for f in report["findings"]:
            m = SITE.match(f["detail"])
            sites.add((f["file"], m.group(1), m.group(2)) if m and f["rule"] == "unregistered_raiser" else (f["file"], f["rule"], f["detail"]))
        findings, extra, gone = len(report["findings"]), sorted(sites - waiting), sorted(waiting - sites)
        ok = code in (0, 8) and not extra and not gone
        detail = f"{len(sites & waiting)} sites wait for RC-08; not listed: {extra}; listed but gone: {gone}"
    elif name == "test_bd_031":
        failed = sorted(set(re.findall(r"^    (\w+)$", text, re.M)))
        ok = failed == ([] if not waiting else ["live_tree_registration_is_clean"])
        detail = f"failed: {failed}"
    elif name == "planted_no_contract":
        ok = code == 5 and "crates/forl-planted/CONTRACT.md" in errors + text
        detail = (errors or text).strip()[:160].replace(str(logs.parent), "WORK")
    elif name.startswith("test_"):
        detail = " ".join(re.findall(r"^test result: .*?failed", text, re.M))
    rows.append({"bead": "RC-02.1", "log_profile": "gate", "lint": name, "exit": code, "ok": ok, "findings": findings,
                 "detail": detail, "commit": commit, "host": f"{platform.machine()}-{platform.system().lower()}",
                 "utc": datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")})
    bad += not ok
with out.open("a", encoding="utf-8") as fh:
    for r in rows:
        line = json.dumps(r, sort_keys=True)
        print(line)
        fh.write(line + "\n")
print(f"{len(rows)} checks, {bad} failed")
sys.exit(8 if bad or len(rows) != 13 else 0)
PY
