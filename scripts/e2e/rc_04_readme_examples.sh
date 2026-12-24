#!/usr/bin/env bash
# RC-04 end to end: every example command of README, run and held against what it printed when its output was recorded.
#
#   rc_04_readme_examples.sh OUT [JOBS]
#
# Builds the examples once, runs all commands JOBS (8) at a time and writes OUT/<triple>/table.tsv: for each command its line in README, its
# arguments, exit, refusal code, seconds, the digest of its output and the verdict. Every column that differs is named with its class: `exact`,
# or `C1` for a floating-point value that is off by one in the last place it prints. C1 is allowed only on another architecture than the one
# that recorded the outputs. Then it holds each number of README's prose against the outputs, and changes one of them to see that this is found.
#
# If an output has changed on purpose:
#   cargo run -p xtask -- readme-examples run --folder TARGET/debug/examples --accept "why it changed"
#
# Exit 0 if all agree, 8 if not, 5 if something cannot be built or read, 9 if it was called wrongly.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_04_readme_examples.sh OUT [JOBS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
out="$1/$triple"
mkdir -p "$out/wrong/tests/fixtures/readme"

packages=(-p forl-flowsheet -p forl-opt -p forl-unitops -p forl-world)
cargo build --locked --examples "${packages[@]}" || exit 5
xtask=$(cargo build --locked -p xtask --message-format=json | sed -n 's/.*"executable":"\([^"]*\/xtask\)".*/\1/p' | tail -n 1)
[ -x "$xtask" ] || { echo "rc_04: xtask was not built" >&2; exit 5; }

begin=$(date +%s)
"$xtask" readme-examples run --folder "$(dirname "$xtask")/examples" --jobs "${2:-8}" --out "$out/table.tsv"
echo "all commands and numbers: $(($(date +%s) - begin)) s"

# The planted fault: one digit of README, 91.17064 g of CO2.
cp tests/fixtures/readme/outputs.txt tests/fixtures/readme/numbers.tsv "$out/wrong/tests/fixtures/readme/"
sed 's/91\.17064/91.17164/' README.md > "$out/wrong/README.md"
line=$(grep -n '91\.17164' "$out/wrong/README.md" | head -n 1 | cut -d: -f1)
[ -n "$line" ] || { echo "rc_04: README has no 91.17064 any more; plant another number" >&2; exit 5; }
if said=$("$xtask" readme-examples check --root "$out/wrong" 2>&1); then
    echo "rc_04: a wrong digit in line $line of README was not found" >&2
    exit 8
fi
grep -q "^README.md:$line: 91.17164 " <<<"$said" || { echo "rc_04: the wrong digit was not named: $said" >&2; exit 8; }
echo "a wrong digit in README is found: README.md:$line"
