#!/usr/bin/env bash
# RC-33.81 once more from the paper itself: reads its charts, foretells both months with FORL and judges, all 1,382 hours. Takes about ten minutes.
#
#   scripts/plant/turbine_seasons/replay.sh PAPER.pdf OUT
#
# PAPER.pdf is the file whose address and digest tests/fixtures/plant/sources.tsv has under condenser-seasons-2015. Its authors reserve all rights, so it
# stays outside the repository, and so do the hours read from it, which land in OUT. OUT must be a new folder. Needs mutool, NumPy, SciPy and cargo.
# The programs beside this file are the ones whose digests the stamped rule names, unchanged. The rule calls join_hours.py table82.py and judge.py judge82.py.
#
# Exit 0 only if the judgment is the one in judged.txt, word for word.
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: replay.sh PAPER.pdf OUT" >&2; exit 1; }
paper=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
mkdir "$2"
out=$(cd "$2" && pwd)
cd "$(dirname "$0")/../../.."
here=scripts/plant/turbine_seasons
python=${PYTHON:-python3}
export PYTHONDONTWRITEBYTECODE=1
want=$(awk -F '\t' '$1 == "condenser-seasons-2015" { print $NF }' tests/fixtures/plant/sources.tsv)
have=$("$python" -I -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "$paper")
[ "$have" = "$want" ] || { echo "this is another file: $have, not $want" >&2; exit 1; }

mkdir "$out/charts"
for page in 4 5; do mutool trace "$paper" $page > "$out/page$page.xml"; done
for month in january july; do
  for figure in 8 9 10 11 12 13; do "$python" -I "$here/read_chart.py" "$out/page4.xml" $figure $month auto "$out/charts/$figure-$month.tsv"; done
  for figure in 14 15 16; do "$python" -I "$here/read_chart.py" "$out/page5.xml" $figure $month auto "$out/charts/$figure-$month.tsv"; done
done
# What the paper prints of the design, and that figure 11 counts in percent.
printf '%s\t%s\n' design_water 7995 design_cold 17 design_steam_temperature 29.56 design_steam 123 scale_11 0.01 > "$out/charts/design.tsv"

for stage in first second all; do "$python" "$here/join_hours.py" scripts/plant "$out/charts" $stage "$out/$stage.tsv"; done
for stage in first second; do
  FORL_SEASONS="$out/$stage.tsv" cargo test --release --locked -p forl-flowsheet --test turbine_seasons -- --ignored --nocapture --test-threads 1 "${stage}_forecast" > "$out/forecast_$stage.txt"
done
"$python" "$here/judge.py" "$out/all.tsv" "$out/forecast_first.txt" "$out/forecast_second.txt" | tee "$out/judged.txt"
diff "$out/judged.txt" "$here/judged.txt" && echo "the same judgment"
