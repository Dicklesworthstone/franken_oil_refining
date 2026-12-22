#!/usr/bin/env bash
# RC-32 end to end: solve 200 generated seasons at 5, 7 and 10 days, bound 30 days by blocks, and print the tables.
#
#   rc_32_horizon.sh OUT [SEEDS]
#
# Writes OUT/<triple>/{windows.txt,season.txt}: one JSON row for each solve or season, then a table. Exit 0 if every season
# has a ceiling above the season that was played in it, otherwise the example's own exit code.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_32_horizon.sh OUT [SEEDS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
out=$1/$triple
seeds=${2:-200}
mkdir -p "$out"
cargo build --locked --release -p forl-opt --example horizon
run() { cargo run --locked -q --release -p forl-opt --example horizon -- "$1" "$seeds"; }
load=$(uptime | sed 's/.*averages*: *//; s/[, ].*//')
{
  echo "# commit $(git rev-parse HEAD); $triple; release build, one core; load average $load"
  run windows
} | tee "$out/windows.txt" | grep -v '^{'
run season | tee "$out/season.txt" | grep -v '^{'
