#!/usr/bin/env bash
# RC-02 end to end: do the workspace lints pass on a clean clone of one commit?
#
#   rc_02_workspace_lints.sh --part registries --work DIR [--commit SHA] [--from REPOSITORY] [--jobs N] [--out DIR]
#   rc_02_workspace_lints.sh --part style --before SHA --format-commit SHA [--format-commit SHA ...] --work DIR [the same options]
#
# Runs on a dsr build host or an rch worker, with that host's cargo environment already set. DIR must not hold a clone
# yet; the script deletes nothing. Part `registries` (RC-02.1) runs the registry, contract, dependency and refusal lints,
# the seven xtask test targets that hold them, and a planted crate without a contract. Part `style` (RC-02.2) runs clippy
# with warnings denied and `cargo fmt --check`, counts both per crate at --before and at the commit, and compares each
# formatting commit with its parent token by token (rc_02_token_compare.py); it writes OUT/style.jsonl.
# `lint refusals` may list only the sites in rc_02_raisers_for_ruling.json, which wait for the owner's ruling (RC-08).
# Prints one JSON line per lint or test, also kept in OUT/lints.jsonl. Exit: 0 all pass | 8 a failure | 9 usage or setup.
set -uo pipefail
HERE=$(cd "$(dirname "$0")/../.." && pwd) || exit 9
FROM=$HERE COMMIT="" WORK="" JOBS=4 PART="" OUT="" BEFORE="" FORMATS=()
while [ $# -gt 0 ]; do
  case "$1" in
    --part) PART=$2 ;; --work) WORK=$2 ;; --commit) COMMIT=$2 ;; --from) FROM=$2 ;; --jobs) JOBS=$2 ;; --out) OUT=$2 ;;
    --before) BEFORE=$2 ;; --format-commit) FORMATS+=("$2") ;;
    *) echo "unknown argument $1" >&2; exit 9 ;;
  esac
  shift 2
done
case "$PART" in
  registries) ;;
  style) [ -n "$BEFORE" ] && [ ${#FORMATS[@]} -gt 0 ] || { echo "--part style needs --before and --format-commit" >&2; exit 9; } ;;
  *) echo "--part must be registries or style" >&2; exit 9 ;;
esac
[ -n "$WORK" ] || { echo "--work is required" >&2; exit 9; }
[ -n "$COMMIT" ] || COMMIT=$(git -C "$FROM" rev-parse HEAD) || exit 9
[ -n "$OUT" ] || { [ "$PART" = style ] && OUT=$HERE/evidence/RC-02.2 || OUT=$HERE/evidence/RC-02.1; }
CLONE=$WORK/clone LOGS=$WORK/logs
[ ! -e "$CLONE" ] || { echo "$CLONE exists" >&2; exit 9; }
mkdir -p "$LOGS" "$OUT" || exit 9
git clone -q --no-hardlinks "$FROM" "$CLONE" && git -C "$CLONE" checkout -q --detach "$COMMIT" || exit 9
cd "$CLONE" || exit 9
export FORL_SOURCE_COMMIT=$COMMIT

if [ "$PART" = style ]; then
  OLD=$WORK/before
  [ ! -e "$OLD" ] || { echo "$OLD exists" >&2; exit 9; }
  git clone -q --no-hardlinks "$FROM" "$OLD" && git -C "$OLD" checkout -q --detach "$BEFORE" || exit 9
  CLIPPY=(cargo clippy --workspace --all-targets --locked --keep-going -j "$JOBS" --message-format json)
  "${CLIPPY[@]}" -- -D warnings > "$LOGS/clippy_after.json" 2> "$LOGS/clippy_after.err"; echo $? > "$LOGS/clippy.rc"
  (cd "$OLD" && "${CLIPPY[@]}" > "$LOGS/clippy_before.json" 2> "$LOGS/clippy_before.err")
  cargo fmt --all --check > "$LOGS/fmt_after.out" 2> "$LOGS/fmt_after.err"; echo $? > "$LOGS/fmt.rc"
  (cd "$OLD" && cargo fmt --all --check > "$LOGS/fmt_before.out" 2> "$LOGS/fmt_before.err")
  python3 scripts/e2e/rc_02_token_compare.py --self-test > "$LOGS/token_self_test.out" 2>&1; echo $? > "$LOGS/token_self_test.rc"
  : > "$LOGS/token_compare.out"; : > "$LOGS/format_files.txt"; WORST=0
  for f in "${FORMATS[@]}"; do
    python3 scripts/e2e/rc_02_token_compare.py --commit "$f" >> "$LOGS/token_compare.out" 2>&1 || WORST=$?
    git diff --name-only "$f^" "$f" >> "$LOGS/format_files.txt" || exit 9
  done
  echo $WORST > "$LOGS/token_compare.rc"
  python3 -I - "$LOGS" "$OUT/style.jsonl" "$COMMIT" "$BEFORE" "${FORMATS[@]}" <<'PY'
import collections, datetime, json, pathlib, platform, re, sys

logs, out, (commit, before, *formatted) = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3:]
crate = lambda path: (re.search(r"(?:^|/)crates/([^/]+)/", path) or re.search(r"(?:^|/)(xtask)/", path) or [0, "workspace"])[1]


def clippy(name):
    """Distinct findings per crate; a build that did not finish is not a count of zero."""
    seen, finished = set(), None
    for line in (logs / name).read_text(encoding="utf-8").splitlines():
        d = json.loads(line)
        if d["reason"] == "build-finished":
            finished = d["success"]
        if d["reason"] != "compiler-message" or not d["message"].get("spans"):
            continue
        m = d["message"]
        s = next((x for x in m["spans"] if x["is_primary"]), m["spans"][0])
        seen.add((s["file_name"], s["line_start"], s["column_start"], (m.get("code") or {}).get("code")))
    return finished, collections.Counter(crate(k[0]) for k in seen)


def hunks(name):
    found = re.findall(r"^Diff in (.+?):\d+:?$", (logs / name).read_text(encoding="utf-8"), re.M)
    return collections.Counter(crate(f) for f in found)


rc = {n: int((logs / f"{n}.rc").read_text()) for n in ("clippy", "fmt", "token_self_test", "token_compare")}
(built, new), (_, old) = clippy("clippy_after.json"), clippy("clippy_before.json")
fmt_new, fmt_old = hunks("fmt_after.out"), hunks("fmt_before.out")
files = collections.Counter(crate(f) for f in (logs / "format_files.txt").read_text().splitlines())
tokens = [json.loads(x) for x in (logs / "token_compare.out").read_text().splitlines() if x.startswith("{")]
differs = collections.Counter(crate(r["file"]) for r in tokens if "file" in r)
base = {"bead": "RC-02.2", "log_profile": "gate", "commit": commit, "before": before, "format_commits": formatted,
        "host": f"{platform.machine()}-{platform.system().lower()}",
        "utc": datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")}
rows = []
for c in sorted({*new, *old, *fmt_new, *fmt_old, *files}):
    rows.append({**base, "crate": c, "clippy": [old[c], new[c]], "fmt_hunks": [fmt_old[c], fmt_new[c]],
                 "files_formatted": files[c], "token_verdict": f"{differs[c]} differ" if differs[c] else "equal" if files[c] else "untouched",
                 "ok": not (new[c] or fmt_new[c] or differs[c])})
summaries = [r for r in tokens if "summary" in r]
compared, unequal = sum(r["files"] for r in summaries), sum(r["findings"] for r in summaries)
checks = {
    "clippy_denied_warnings": (rc["clippy"] == 0 and built is True, f"{sum(old.values())} findings before, {sum(new.values())} after"),
    "fmt_check": (rc["fmt"] == 0, f"{sum(fmt_old.values())} hunks before, {sum(fmt_new.values())} after"),
    "token_self_test": (rc["token_self_test"] == 0, (logs / "token_self_test.out").read_text().strip()[-200:]),
    "token_compare": (rc["token_compare"] == 0 and len(summaries) == len(formatted) and compared == sum(files.values()) and unequal == 0,
                      f"{compared} files compared in {len(summaries)} commits, {unequal} differ"),
}
rows += [{**base, "check": k, "ok": ok, "detail": detail} for k, (ok, detail) in checks.items()]
text = "".join(json.dumps(r, sort_keys=True) + "\n" for r in rows)
print(text, end="")
with out.open("a", encoding="utf-8") as fh:
    fh.write(text)
bad = sum(not r["ok"] for r in rows)
print(f"{len(rows)} rows, {bad} failed")
sys.exit(8 if bad else 0)
PY
  exit
fi

cargo build --locked -q -p xtask -j "$JOBS" > "$LOGS/build.log" 2>&1 || { tail -5 "$LOGS/build.log" >&2; exit 9; }
TARGETS=(bd_021 bd_023 bd_024 bd_027 bd_030_tombstone bd_031 bd_032)
cargo test --locked -q -p xtask --no-run -j "$JOBS" "${TARGETS[@]/#/--test=}" > "$LOGS/build_tests.log" 2>&1 \
  || { tail -5 "$LOGS/build_tests.log" >&2; exit 9; }

run() {  # name, command...: keep the output and the exit code
  local name=$1; shift
  "$@" > "$LOGS/$name.out" 2> "$LOGS/$name.err"
  echo $? > "$LOGS/$name.rc"
}
# On macOS every cargo call copies its binaries into the target folder anew. A test that starts xtask at that moment does not
# find it, so the lints use a copy of their own and the test targets run one after another.
cp "${CARGO_TARGET_DIR:-target}/debug/xtask" "$WORK/xtask" || exit 9
X=("$WORK/xtask")
run lint_check-scope "${X[@]}" check-scope &
run lint_registries_M0 "${X[@]}" lint registries --installed M0 &
run lint_check-deps "${X[@]}" check-deps &
run lint_deps "${X[@]}" lint deps &
run lint_refusals "${X[@]}" lint refusals &
for t in "${TARGETS[@]}"; do run "test_$t" cargo test --locked -q -p xtask --test "$t"; done &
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
