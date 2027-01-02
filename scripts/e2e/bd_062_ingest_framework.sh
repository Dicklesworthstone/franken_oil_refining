#!/usr/bin/env bash
# BD-062 end to end: a source is fetched from a server on this machine with the real curl, stored, and read as it was known on a day. About a minute
# after the build.
#
#   bd_062_ingest_framework.sh OUT      OUT is a new folder
#
#   1  an honest table comes in, every observation has its vintage, and the key stands nowhere in what was written
#   2  the same bytes in another store give the same digest
#   3  a damaged blob refuses 505, and   4  a missing one 506
#   5  a renamed column refuses 902, and 6  an id that a spreadsheet has changed 511
#   7  April, June and the 11th of May; the 100 of 2017 and the 80 of today; who may be read on a day and who refuses 510
#   8  no archived bytes of a source that is not free stand in this repository
#   9  no budget (919), another catalogue (915), no grant (508): nobody is asked. Other terms (514): the data is not asked for
#  10  a mirror answers for a publisher that turns programs away, and its terms join the label; a passing fault is asked again
#
# Writes OUT/e2e.jsonl, a line for each check, and OUT/ingest.jsonl and OUT/refusals.jsonl, what the program said. Exit: 0 all hold; 1 one does not; 2 usage.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2
[ $# -eq 1 ] || { echo "usage: $0 OUT" >&2; exit 2; }
mkdir "$1" || exit 2
cargo build --locked -p forl-ingest --example ingest_run || { echo "FAIL the program does not build"; exit 1; }
target=$(cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
if cargo test --locked -p forl-ingest --test bd_062 repository > "$1/repository.log" 2>&1 && grep -q '^test result: ok. 1 passed' "$1/repository.log"; then scan=ok; else scan=FAILED; fi
exec python3 -I scripts/e2e/bd_062_ingest_framework.py "$target/debug/examples/ingest_run" "$1" "$scan"
