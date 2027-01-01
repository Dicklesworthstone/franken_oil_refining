#!/usr/bin/env bash
# RC-20.1 end to end: withhold a fifth of a table by hash, let an author read the rest, and find every planted fault.
#
#   rc_20_seal.sh FOLDER               the whole path over a made-up table, in a new folder; nothing is stamped
#   rc_20_seal.sh --verify-only STORE  the seals in holdouts/: the chain, both stamps, and the authoring store of the last one
#
# It never seals the real family: that happens once, by hand (crates/forl-ingest/CONTRACT.md, "Real seals").
# Exit: 0 pass; 1 a step failed or a planted fault went unnoticed; 2 usage.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
[ $# -ge 1 ] || { echo "usage: $0 FOLDER | --verify-only STORE" >&2; exit 2; }

fail() { echo "FAIL $*"; exit 1; }
cargo build --locked -p forl-ingest --example seal_records || fail "the runner does not build"
target=$(cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
run="$target/debug/examples/seal_records"

if [ "$1" = --verify-only ]; then
  [ $# -eq 2 ] || { echo "usage: $0 --verify-only STORE" >&2; exit 2; }
  python3 scripts/holdout/seal_ledger.py check || fail "the chain of seals does not hold"
  work=$(mktemp -d)
  last=$(find holdouts -mindepth 1 -maxdepth 1 -type d | sort | tail -1)
  python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["record"], end="")' "$last/seal.json" > "$work/record.txt"
  "$run" view "$work/record.txt" "$2" || fail "an author cannot read the released records"
  echo "PASS $last"
  exit 0
fi

work=$1
mkdir "$work" || exit 2
mkdir "$work/private"
chmod 700 "$work/private"
# 1,000 samples in 1,150 records: some samples have two, and both must fall on one side.
python3 - "$work" <<'EOF'
import os, sys
rows = [f"{10000 + i % 1000},{i},\"field, {i}\",{0.8 + i / 10000:.4f}" for i in range(1150)]
with open(os.path.join(sys.argv[1], "private", "table.csv"), "w", encoding="utf-8", newline="") as fh:
    fh.write("sample,row,place,gravity\r\n" + "".join(row + "\r\n" for row in rows))
for name in ("salt", "other_salt"):
    with open(os.path.join(sys.argv[1], "private", name), "wb") as fh:
        fh.write(os.urandom(32))
EOF
shape=(sample digits 5 5)
"$run" seal "$work/private/table.csv" "${shape[@]}" made-up "$work/private/salt" "$work/private/custody" "$work/authoring" \
  > "$work/record.txt" || fail "seal"
grep -E '^(samples|samples_withheld|records_withheld|records_released) ' "$work/record.txt"
grep -qx "samples_withheld 200" "$work/record.txt" || fail "not a fifth of the samples"
"$run" view "$work/record.txt" "$work/authoring" || fail "an honest read was refused"
"$run" audit "$work/record.txt" "$work/authoring" "$work/private/table.csv" "${shape[@]}" "$work/private/salt" \
  "$work/private/custody" || fail "audit"

refused() { # WHAT COMMAND...: the command must fail
  local what=$1
  shift
  if "$@" > "$work/planted.txt" 2>&1; then fail "went unnoticed: $what"; fi
  echo "refused: $what ($(tail -1 "$work/planted.txt"))"
}
sed 's/^precedes .*/precedes RC-20.9/' "$work/record.txt" > "$work/other_parser.txt"
refused "a record for another parser" "$run" view "$work/other_parser.txt" "$work/authoring"
sed 's/^withheld_per_mille 200/withheld_per_mille 100/' "$work/record.txt" > "$work/smaller.txt"
refused "a record that claims a smaller share" "$run" view "$work/smaller.txt" "$work/authoring"
refused "the custody store in place of the authoring store" "$run" view "$work/record.txt" "$work/private/custody"
refused "another salt" "$run" audit "$work/record.txt" "$work/authoring" "$work/private/table.csv" "${shape[@]}" \
  "$work/private/other_salt" "$work/private/custody"
sed 's/^10000,/10001,/' "$work/private/table.csv" > "$work/private/one_less.csv"
refused "a table that lacks one sample" "$run" audit "$work/record.txt" "$work/authoring" "$work/private/one_less.csv" \
  "${shape[@]}" "$work/private/salt" "$work/private/custody"
refused "a second seal over the same stores" "$run" seal "$work/private/table.csv" "${shape[@]}" made-up \
  "$work/private/salt" "$work/private/custody" "$work/authoring"
cp -R "$work/authoring" "$work/leaked"
cp "$work"/private/custody/cas/* "$work/leaked/cas/"
refused "withheld records copied to the authoring side" "$run" audit "$work/record.txt" "$work/leaked" \
  "$work/private/table.csv" "${shape[@]}" "$work/private/salt" "$work/private/custody"
echo "PASS"
