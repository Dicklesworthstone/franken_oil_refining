#!/usr/bin/env bash
# RC-09.2 end to end: a made-up month through the gym contract, once whole and once again from saved points.
#
#   rc_09_runner.sh OUT [CUTS]
#
# Writes OUT/<triple>/month.csv (one row for each call: event, residuals of element, mass and energy, state digest) and
# OUT/<triple>/restore.csv (one row for each saved point: the final digest after going on from there). Exit 0 if every residual
# is zero and every final digest is the same, 8 if not.
set -euo pipefail
cd "$(dirname "$0")/../.."
[ $# -ge 1 ] || { echo "usage: rc_09_runner.sh OUT [CUTS]" >&2; exit 9; }
triple=$(rustc -vV | sed -n 's/^host: //p')
out=$1/$triple
mkdir -p "$out"
cargo build --locked -p forl-world --example provisional_season
season() { cargo run --locked -q -p forl-world --example provisional_season -- "$@"; }
season run > "$out/month.csv"
season restore "${2:-24}" > "$out/restore.csv"
exec python3 -I - "$out" <<'EOF'
import csv, pathlib, sys

out = pathlib.Path(sys.argv[1])
month, points = [
    list(csv.DictReader(line for line in (out / name).open() if not line.startswith("#")))
    for name in ["month.csv", "restore.csv"]
]
residuals = ["element_residual", "mass_residual_fg", "energy_residual_j", "every_interval_j"]
left = [row["step"] for row in month if any(row[name] != "0" for name in residuals)]
finals = {row["digest"] for row in points}
day = int(month[-1]["t_ns"]) / 86400e9
print(f"{len(month)} calls to day {day:g}, {len(left)} with a residual")
print(f"{len(points) - 1} saved points, {len(finals)} final digest(s)")
sys.exit(8 if left or day != 30 or len(finals) != 1 or len(points) < 21 else 0)
EOF
