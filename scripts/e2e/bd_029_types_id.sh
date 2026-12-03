#!/usr/bin/env bash
# BD-029 end to end: forl-types' identities, canonical codec and Digest32 on the native host (no mocks).
#
# Steps (bead BD-029, "End-to-end scripts"):
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); absent -> exit 2
#   2  `cargo test -p forl-types --test bd_029` exits 0; its test count is recorded
#   3  the golden codec vectors: bd_029_golden's pinned table passes and its digest goes to golden_digest.txt; given
#      FORL_BD029_OTHER_DIGEST (the other ISA's golden_digest.txt), the two files must be byte-identical
#   4  the strict-string refusals through the public parse API (bd_029_ids): planted float-coerced and zero-stripped
#      cells refuse 511 with exit 5, honest cells parse
#   5  the decoder fuzz (bd_029_golden's structure-aware mutation, 10^4 per codec type): zero panics, every accepted
#      mutant canonical
#   6  `cargo tree -p forl-types -e normal` names only forl-types and fs-blake3; no IO symbol in crates/forl-types/src;
#      `xtask lint deps --only L-2` exits 0
#   7  `GradeToken::parse("WCS")` refuses 112 grade_token_bare_name with exit 3, and `grade:wcs-hardisty` parses
#      (bd_029's source_ids_preserve_text_and_reject_coercion asserts both on the public API)
# Output: $OUT/<host triple>/ (default evidence/BD-029/<triple>/) with one log per step and its BLAKE3. Each test log
# starts with `# command: cargo test -p forl-types --test <target>`. Absolute paths are written as $CARGO_TARGET_DIR
# and `.`. Exit 0 only if every step passes; otherwise the number of the failed step, named on stderr.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_029_types_id: step 1: the job budget is undeclared ($v unset); refusing (§72.2 rule 8)" >&2
    exit 2
  fi
done
JOBS=${FORL_JOB_CORES}
TRIPLE=$(rustc -vV | sed -n 's/^host: //p')
[ -n "$TRIPLE" ] || { echo "bd_029_types_id: step 1: rustc -vV gave no host triple" >&2; exit 2; }
OUT=${FORL_BD029_OUT:-evidence/BD-029}/$TRIPLE
mkdir -p "$OUT" || exit 2
TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
# rch workers receive no .git: the dispatcher passes the commit (AGENTS.md); a git checkout reads it itself.
REVISION=${FORL_SOURCE_COMMIT:-$(git rev-parse HEAD 2>/dev/null || echo unknown)}
HERE=$PWD

# scrub: absolute build and checkout paths never enter the evidence.
scrub() { sed -e "s|$TARGET_DIR|\$CARGO_TARGET_DIR|g" -e "s|$HERE|.|g"; }

# run_test STEP TARGET LOG [FILTER...]: one cargo test target, its log at $OUT/LOG with the command line first.
run_test() {
  local step=$1 target=$2 log="$OUT/$3"
  shift 3
  {
    echo "# command: cargo test -p forl-types --test $target"
    echo "# argv: cargo test -p forl-types --test $target --locked -j $JOBS $* (budget: $FORL_JOB_CORES cores, $FORL_JOB_MEM_GB GB, $FORL_JOB_WALL_MIN min)"
    echo "# revision: $REVISION; host: $TRIPLE"
    cargo test -p forl-types --test "$target" --locked -j "$JOBS" "$@" 2>&1
  } | scrub > "$log"
  local rc=${PIPESTATUS[0]}
  if [ "$rc" -ne 0 ] || ! grep -q '^test result: ok\.' "$log" || grep -q '^test result: FAILED' "$log"; then
    echo "bd_029_types_id: step $step: cargo test --test $target failed (see $log)" >&2
    return 1
  fi
  local n
  n=$(grep -E '^test result: ok\.' "$log" | awk '{s+=$4} END {print s+0}')
  if [ "$n" -eq 0 ]; then
    echo "bd_029_types_id: step $step: --test $target ran zero tests" >&2
    return 1
  fi
  echo "step $step: $target passed $n test(s)"
}

run_test 2 bd_029 test_bd_029.txt || exit 2

run_test 3 bd_029_golden test_bd_029_golden_vectors.txt golden_codec_vectors_are_pinned -- --nocapture || exit 3
digest=$(sed -n 's/^golden table digest \([0-9a-f]\{64\}\) over \([0-9]*\) rows$/\1 \2/p' "$OUT/test_bd_029_golden_vectors.txt")
[ -n "$digest" ] || { echo "bd_029_types_id: step 3: no golden table digest in the log" >&2; exit 3; }
printf 'golden table digest %s rows\n' "$digest" > "$OUT/golden_digest.txt"
if [ -n "${FORL_BD029_OTHER_DIGEST:-}" ]; then
  cmp -s "$OUT/golden_digest.txt" "$FORL_BD029_OTHER_DIGEST" || {
    echo "bd_029_types_id: step 3: golden digest differs from $FORL_BD029_OTHER_DIGEST" >&2
    exit 3
  }
  echo "step 3: golden digest identical to the other ISA's"
fi
run_test 4 bd_029_ids test_bd_029_ids.txt || exit 4

run_test 5 bd_029_golden test_bd_029_golden_fuzz.txt decoders_survive_structure_aware_mutation -- --nocapture || exit 5
grep -q 'mutants decoded, each canonical' "$OUT/test_bd_029_golden_fuzz.txt" || {
  echo "bd_029_types_id: step 5: the fuzz summary line is missing" >&2
  exit 5
}

tree=$(cargo tree -p forl-types -e normal --prefix none --format '{p}' --locked 2>&1 | awk '{print $1}' | sort -u)
printf '%s\n' "$tree" > "$OUT/cargo_tree.txt"
[ "$(printf '%s\n' "$tree" | tr '\n' ' ')" = "forl-types fs-blake3 " ] || {
  echo "bd_029_types_id: step 6: forl-types' normal dependencies are not exactly fs-blake3: $tree" >&2
  exit 6
}
if grep -rnE 'std::(fs|net|process|env)\b|std::io::(stdin|stdout|stderr)\b' crates/forl-types/src > "$OUT/io_symbols.txt"; then
  echo "bd_029_types_id: step 6: IO symbols in crates/forl-types/src (see $OUT/io_symbols.txt)" >&2
  exit 6
fi
cargo run -q --locked -j "$JOBS" -p xtask -- lint deps --root . --only L-2 2>&1 | scrub > "$OUT/lint_deps_l2.txt"
[ "${PIPESTATUS[0]}" -eq 0 ] || { echo "bd_029_types_id: step 6: lint deps --only L-2 failed" >&2; exit 6; }
echo "step 6: forl-types depends on fs-blake3 only, names no IO symbol, and L-2 is clean"

run_test 7 bd_029 test_bd_029_grade_token.txt source_ids_preserve_text_and_reject_coercion -- --exact || exit 7

# The digest list names its files explicitly, so it never digests itself while it is being written.
files=(cargo_tree.txt golden_digest.txt io_symbols.txt lint_deps_l2.txt test_bd_029.txt test_bd_029_golden_vectors.txt
  test_bd_029_ids.txt test_bd_029_golden_fuzz.txt test_bd_029_grade_token.txt)
digests=$(cargo run -q --locked -j "$JOBS" -p xtask -- digest "${files[@]/#/$OUT/}" 2>&1) ||
  { echo "bd_029_types_id: the evidence digests failed: $digests" >&2; exit 2; }
printf '%s\n' "$digests" | scrub > "$OUT/digests.txt"
echo "bd_029_types_id: all seven steps pass on $TRIPLE; evidence in $OUT"
