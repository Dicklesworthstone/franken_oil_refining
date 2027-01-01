#!/usr/bin/env bash
# BD-281 end to end: G-SUB-RESOLVE on a native host, under the committed franken-stack.lock. No mocks: BD-039's and
# BD-281.1's own runs are made again on this tree, and `xtask select-closure` decides over what both hosts have shown.
#
# Steps:
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN; absent: exit 2, 919), and the
#      commit is known in full (from git or FORL_SOURCE_COMMIT; otherwise exit 2);
#      `cargo test -p xtask --test bd_281` passes, with the feature `vv` too, and xtask is built with it
#   2  the committed lock proceeds, and a changed one is refused 901, exit 8, before anything runs
#   3  the locked smoke: the whole workspace builds from the locked graph, and the tests of each crate that names a
#      foundation pass
#   4  BD-039's run holds on this tree, and its candidate is the committed lock in everything but the state
#   5  BD-281.1's run holds in the committed mode: every runtime clause, and its refusals of another lock
#      After it the last line of gate.jsonl says that every step held, and names clauses.jsonl by its digest
#   6  the decision. While the other host's folder is not there it says Pending, and that is no failure of this run
#   7  a receipt, and the digests of what this host measured
# Output below $FORL_BD281_OUT (default evidence/BD-281): selected_closure.json and kill_flg_01.jsonl, and in <host triple>/
# gate.jsonl, clauses.jsonl, run_g_sub_resolve.json, run_int_as_001.json, bd_039.json and runtime_clauses.json (the receipts
# of the two runs), test_bd_281.txt, receipt.json and digests.txt. The verdicts (selected_closure.json, kill_flg_01.jsonl and
# the run_*.json) change when the other host's folder arrives, so the receipt and digests.txt leave them out. Once both
# folders are in one place, `xtask select-closure` writes them for good.
# Exit 0 only if every step holds, otherwise the number of the first one that does not (9: the script itself failed).
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "{\"refused\": true, \"code\": 919, \"name\": \"job_budget_undeclared\", \"missing\": \"$v\"}"
    exit 2
  fi
done
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_281: rustc -vV gave no host triple" >&2; exit 2; }
[ -s franken-stack.lock ] || { echo "bd_281: no franken-stack.lock is committed" >&2; exit 2; }
ALL=${FORL_BD281_OUT:-evidence/BD-281}
OUT=$ALL/$TRIPLE
mkdir -p "$OUT" || exit 2
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
[[ $REVISION =~ ^[0-9a-f]{40}$ ]] || { echo "bd_281: '$REVISION' is no commit; name it in FORL_SOURCE_COMMIT" >&2; exit 2; }
rm -f "$OUT"/{gate.jsonl,clauses.jsonl,bd_039.json,runtime_clauses.json,test_bd_281.txt,receipt.json,digests.txt}
# An older verdict, of either host, must not outlive the records that it came from.
rm -f "$ALL"/{selected_closure.json,kill_flg_01.jsonl} "$ALL"/*/run_{g_sub_resolve,int_as_001}.json
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
export FORL_SOURCE_COMMIT=$REVISION
WORK=$(mktemp -d "${FORL_SCRATCH:-${TMPDIR:-/tmp}}/forl-bd281.XXXXXX") || exit 2
trap 'rm -r -- "$WORK"' EXIT
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$PWD|.|g" -e "s|$WORK|\$SCRATCH|g"; }

tested() {
  echo "# command: cargo test -p xtask --test bd_281${1:+ --features $1}"
  echo "# revision: $REVISION; host: $TRIPLE"
  cargo test --locked -j "$FORL_JOB_CORES" -p xtask --test bd_281 ${1:+--features "$1"} 2>&1 < /dev/null
}
ran=()
for features in "" vv; do
  tested "$features" > "$WORK/tested.txt"
  code=$?
  scrub < "$WORK/tested.txt" >> "$OUT/test_bd_281.txt"
  ran+=("$(grep -E '^test result: ok\.' "$WORK/tested.txt" | awk '{s += $4} END {print s + 0}')")
  [ "$code" -eq 0 ] && [ "${ran[${#ran[@]}-1]}" -gt 0 ] \
    || { echo "bd_281: step 1: the test failed or ran nothing (see $OUT/test_bd_281.txt)" >&2; exit 1; }
done
XTASK=$(cargo build -q --locked -j "$FORL_JOB_CORES" -p xtask --features vv --message-format json < /dev/null \
  | python3 -I -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m["target"]["name"] == "xtask" and m["executable"]: print(m["executable"])')
[ -x "$XTASK" ] || { echo "bd_281: step 1: xtask was not built" >&2; exit 1; }
# BD-039's run builds xtask without the feature, in the same place.
cp "$XTASK" "$WORK/xtask" && XTASK=$WORK/xtask || exit 2
echo "step 1: ${ran[0]} tests pass, and ${ran[1]} with the feature vv"

python3 -I -B scripts/e2e/bd_281_core_select.py "$XTASK" "$WORK" "$ALL" "$TRIPLE" "$REVISION" "$FORL_JOB_CORES"
FAILED=$?

[ "$FAILED" -ne 9 ] || { echo "bd_281: the script failed, which says nothing about the closure; no receipt is written" >&2; exit 9; }
rustc -vV > "$WORK/rustc.txt"
cargo -V > "$WORK/cargo.txt"
printf '{"bead": "BD-281", "command": "scripts/e2e/bd_281_core_select.sh", "budget": {"cores": %s, "mem_gb": %s, "wall_min": %s}}\n' \
  "$FORL_JOB_CORES" "$FORL_JOB_MEM_GB" "$FORL_JOB_WALL_MIN" > "$WORK/job.json"
RESULT=(--result pass)
[ "$FAILED" -eq 0 ] || RESULT=(--result fail --failed-step "$FAILED")
MADE=()
ARTIFACTS=()
for f in "$OUT"/{gate.jsonl,clauses.jsonl,bd_039.json,runtime_clauses.json,test_bd_281.txt}; do
  [ -s "$f" ] || continue
  name=${f##*/}
  MADE+=("$f")
  ARTIFACTS+=(--artifact "${name%%.*}=$f")
done
FRANKENSIM=$(sed -n 's/^frankensim = "\(.*\)"$/\1/p' franken-stack.lock)
"$XTASK" receipt write --out "$OUT/receipt.json" --root . --bead BD-281 \
  --ts-utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --rustc-vv "$WORK/rustc.txt" --cargo-v "$WORK/cargo.txt" \
  --channel "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)" --profile dev --source-commit "$REVISION" \
  --job-manifest "$WORK/job.json" --host-scope native --host-label "$TRIPLE" "${RESULT[@]}" \
  --verified-by LocalSelfVerified --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml --input franken-stack.lock=franken-stack.lock \
  "${ARTIFACTS[@]}" --note "FrankenSim $FRANKENSIM" > /dev/null < /dev/null \
  || { echo "bd_281: step 7: the receipt was not written" >&2; exit 7; }
"$XTASK" receipt validate "$OUT/receipt.json" > /dev/null || { echo "bd_281: step 7: the receipt does not validate" >&2; exit 7; }
"$XTASK" digest "${MADE[@]}" "$OUT/receipt.json" franken-stack.lock Cargo.lock < /dev/null | scrub > "$OUT/digests.txt" || exit 7
if [ "$FAILED" -ne 0 ]; then
  echo "bd_281: step $FAILED does not hold; the receipt says fail" >&2
  exit "$FAILED"
fi
echo "bd_281: every step holds on $TRIPLE; evidence in $OUT"
