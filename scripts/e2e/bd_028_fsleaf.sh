#!/usr/bin/env bash
# BD-028 end to end: the FrankenSim leaf-closure receipt for one candidate revision on one native host. Run it once
# per candidate on native aarch64 and once on native x86-64, then once in `combine` mode. No mocks: a real FrankenSim
# checkout with its constellation siblings, the real nightly-2026-08-31 toolchain and real `cargo test` runs.
#
# Steps (bead BD-028, "End-to-end scripts"):
#   1  the job budget (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN, FORL_JOB_SCRATCH_GB) and $BUILD_SSD are
#      declared, else exit 2 (919 job_budget_undeclared); xtask is built (or taken from $XTASK)
#   2  the FrankenSim checkout resolves to a 40-hex commit, is clean and read-only, and is on FSLEAF_PIN_PREFIX when
#      one is given; each constellation sibling (FrankenSim's constellation.lock) is at its pinned head, clean and
#      read-only (xtask receipt fsleaf-checkout). A defect exits 8; an unreadable checkout exits 5
#   3  rustup has nightly-2026-08-31 and `rustc -Vv` prints it on stdout, else exit 5
#   4  for each of the 13 crates: `cargo +nightly-2026-08-31 test -p <crate> --locked`, with CARGO_TARGET_DIR under
#      $BUILD_SSD; one forl.fsleaf.run.v1 row per run. A crate absent at the revision is a Fail row, never skipped
#   5  the core_hash_leaf arm: the fs-blake3 row and its passed vector tests, reported as its own arm
#   6  the leaf manifest and the forl.receipt.v1 record are written to $OUT and verified (xtask receipt
#      verify-fsleaf): exit 0 when well formed, whether the verdict is Pass or Fail; exit 8 when the verifier
#      rejects them
#   7  `bd_028_fsleaf.sh combine`: the closure over every manifest in $OUT; a candidate passes only when both ISAs
#      pass at the same revision. Exit 0 when the closure is well formed (Pass or Fail), 8 when it is refused
#
# Required environment for a run:
#   BUILD_SSD                                                       the build volume (no target dir is hardcoded)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN, FORL_JOB_SCRATCH_GB   the declared job budget (§72.2 rule 8)
#   FSLEAF_FS_ROOT   the FrankenSim checkout, made read-only by the caller; its siblings live beside it
#   FSLEAF_LABEL     the candidate's label (A, P, B, ...); FSLEAF_REASON  why this revision is a candidate
# Optional: FSLEAF_PIN_PREFIX (the plan's printed prefix, e.g. f2cc89fb85), FORL_SOURCE_COMMIT (when this tree is not
#   a git work tree), FORL_HOST_LABEL, FORL_HOST_SCOPE (default native), FORL_VERIFIED_BY (default LocalSelfVerified),
#   FORL_BD028_OUT (default evidence/BD-028), XTASK (a built xtask binary).
# The step log, rows, manifest and receipt never record an absolute path: $BUILD_SSD and the checkout path are withheld.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-028
PIN=nightly-2026-08-31
OUT=${FORL_BD028_OUT:-evidence/BD-028}
T0=$(date +%s)
HOST_TRIPLE=unknown
HOST_SCOPE=${FORL_HOST_SCOPE:-native}
HOST_LABEL=${FORL_HOST_LABEL:-$(hostname -s 2>/dev/null || echo unknown)}
LABEL=${FSLEAF_LABEL:-}
STEPLOG=""
PENDING=""
CRATES="fs-blake3 fs-casebook fs-detaudit fs-eproc fs-evidence fs-ivl fs-math fs-matdb fs-mms fs-qty fs-thermochem fs-voi fs-vvreg"

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }
b3() { if [ -x "${XTASK:-}" ]; then "$XTASK" digest "$1" | cut -d' ' -f1; else echo "-"; fi; }

# logstep STEP NAME EXIT START OUTPUT_DIGEST REFUSAL DETAIL [CRATE]
logstep() {
  local line crate=null
  [ -n "${8:-}" ] && crate="\"$8\""
  line=$(printf '{"bead": "%s", "candidate": "%s", "crate": %s, "detail": "%s", "duration_s": %s, "exit": %s, "host": {"label": "%s", "scope": "%s", "triple": "%s"}, "log_profile": "e2e", "name": "%s", "output_digest": "%s", "refusal": %s, "step": %s, "test": "scripts/e2e/bd_028_fsleaf.sh", "ts_utc": "%s"}' \
    "$BEAD" "$(jstr "$LABEL")" "$crate" "$(jstr "$7")" "$(( $(date +%s) - $4 ))" "$3" "$(jstr "$HOST_LABEL")" \
    "$HOST_SCOPE" "$HOST_TRIPLE" "$2" "$5" "$6" "$1" "$(utc)")
  echo "$line" >&2
  if [ -n "$STEPLOG" ]; then echo "$line" >> "$STEPLOG"; else PENDING="$PENDING$line
"; fi
}

open_steplog() { # open_steplog FILE: flush the lines logged before the host triple was known
  STEPLOG=$1
  mkdir -p "$(dirname "$STEPLOG")" || exit 5
  printf '%s' "$PENDING" >> "$STEPLOG"
  PENDING=""
}

fail() { # fail STEP NAME START DETAIL EXIT REFUSAL
  logstep "$1" "$2" "$5" "$3" "-" "${6:-null}" "$4"
  echo "bd_028_fsleaf: step $1 ($2) refused: $4" >&2
  exit "$5"
}

redact() { sed -e "s|$(pwd)|.|g" -e "s|${BUILD_SSD:-/nonexistent-build-ssd}|\$BUILD_SSD|g" -e "s|${FS_ABS:-/nonexistent-fs-root}|\$FSLEAF_FS_ROOT|g"; }

build_xtask() { # sets XTASK, or exits 2
  if [ -x "${XTASK:-}" ]; then return 0; fi
  # shellcheck source=../env/forl_cargo_env.sh
  . scripts/env/forl_cargo_env.sh || return 2
  local S; S=$(date +%s)
  if ! cargo build --locked -q -p xtask >&2; then
    logstep 1 declarations 2 "$S" "-" '"xtask_build"' "cargo build -p xtask failed"
    exit 2
  fi
  XTASK="$CARGO_TARGET_DIR/debug/xtask"
}

# ---- step 7: combine mode -------------------------------------------------------------------------------------------
if [ "${1:-}" = combine ]; then
  S=$(date +%s)
  LABEL=all
  build_xtask
  HOST_TRIPLE=$(rustc -Vv 2>/dev/null | awk '/^host:/ {print $2}')
  open_steplog "$OUT/e2e-combine.jsonl"
  shopt -s nullglob
  MANIFESTS=("$OUT"/manifest-*.json)
  RECEIPTS=("$OUT"/receipt-*.jsonl)
  if [ "${#MANIFESTS[@]}" -eq 0 ]; then
    fail 7 combine "$S" "no manifest under $OUT" 5 '"input_missing"'
  fi
  CLOSURE="$OUT/closure.json"
  if [ -e "$CLOSURE" ]; then
    fail 7 combine "$S" "$CLOSURE exists; a closure is never rewritten (a re-run opens a new scope)" 2 '"exists"'
  fi
  "$XTASK" receipt fsleaf-combine --out "$CLOSURE" "${MANIFESTS[@]}" > "$OUT/combine-report.json" 2> "$OUT/combine-stderr.txt"
  RC=$?
  if [ "$RC" -ne 0 ]; then
    fail 7 combine "$S" "fsleaf-combine refused the manifests (exit $RC): $(head -c 600 "$OUT/combine-stderr.txt")" "$RC" '"closure_refused"'
  fi
  "$XTASK" receipt verify-fsleaf "$CLOSURE" "${MANIFESTS[@]}" "${RECEIPTS[@]}" > "$OUT/verifier-output.json" 2> "$OUT/verifier-stderr.txt"
  RC=$?
  VB3=$(b3 "$OUT/verifier-output.json")
  if [ "$RC" -ne 0 ]; then
    fail 7 combine "$S" "verify-fsleaf rejected the evidence (exit $RC); see verifier-stderr.txt" 8 '"verifier_rejected"'
  fi
  logstep 7 combine 0 "$S" "$(b3 "$CLOSURE")" null "closure over ${#MANIFESTS[@]} manifests and ${#RECEIPTS[@]} receipts; verifier output blake3 $VB3"
  echo "bd_028_fsleaf: closure $(b3 "$CLOSURE") verified" >&2
  exit 0
fi

# ---- step 1: declarations -------------------------------------------------------------------------------------------
S=$(date +%s)
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN FORL_JOB_SCRATCH_GB; do
  if [ -z "${!v:-}" ]; then
    fail 1 declarations "$S" "$v is not set; every job declares cores, memory, wall and scratch" 2 '"919 job_budget_undeclared"'
  fi
done
for v in FSLEAF_FS_ROOT FSLEAF_LABEL FSLEAF_REASON; do
  [ -n "${!v:-}" ] || fail 1 declarations "$S" "$v is not set" 2 '"usage"'
done
if [ -z "${BUILD_SSD:-}" ] || [ ! -d "$BUILD_SSD" ] || [ ! -w "$BUILD_SSD" ]; then
  fail 1 declarations "$S" "BUILD_SSD is unset, missing or read-only; no build directory is derived otherwise" 2 '"build_ssd"'
fi
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  FORL_COMMIT=$(git rev-parse HEAD)
else
  FORL_COMMIT=${FORL_SOURCE_COMMIT:-}
fi
case "$FORL_COMMIT" in
  [0-9a-f]*) [ "${#FORL_COMMIT}" -eq 40 ] || fail 1 declarations "$S" "no 40-hex FORL commit" 2 '"source_commit"' ;;
  *) fail 1 declarations "$S" "no 40-hex FORL commit (set FORL_SOURCE_COMMIT)" 2 '"source_commit"' ;;
esac
FS_TARGET="${BUILD_SSD%/}/build/bd028-fsleaf/$LABEL/target"
mkdir -p "$FS_TARGET" || fail 1 declarations "$S" "cannot create the FrankenSim target dir under \$BUILD_SSD" 2 '"build_ssd"'
build_xtask
WALL_S=$(awk -v w="$FORL_JOB_WALL_MIN" 'BEGIN { printf "%d", w * 60 }')
DEADLINE=$(( T0 + WALL_S ))
logstep 1 declarations 0 "$S" "-" null "budget cores=$FORL_JOB_CORES mem_gb=$FORL_JOB_MEM_GB wall_min=$FORL_JOB_WALL_MIN scratch_gb=$FORL_JOB_SCRATCH_GB; FrankenSim target dir \$BUILD_SSD/build/bd028-fsleaf/$LABEL/target; forl $FORL_COMMIT"

# ---- step 3 (toolchain) runs before step 2 logs, so the step log can be named by host triple --------------------
S3=$(date +%s)
W=$(mktemp -d "${BUILD_SSD%/}/build/bd028-fsleaf/work.XXXXXX") || fail 1 declarations "$S3" "cannot create a work dir" 2 '"build_ssd"'
# Run a private copy of xtask: on a shared build host a scratch cleaner may remove the xtask target dir during the
# long crate builds (observed on the first real run, where the binary vanished before the 13th row was written).
cp "$XTASK" "$W/xtask" || fail 1 declarations "$S3" "cannot copy xtask into the work dir" 2 '"build_ssd"'
XTASK="$W/xtask"
if ! rustup toolchain list 2>/dev/null | awk '{print $1}' | grep -q "^$PIN"; then
  fail 3 toolchain "$S3" "rustup has no $PIN toolchain (input missing)" 5 '"toolchain_missing"'
fi
# Only stdout is `rustc -Vv` verbatim: rustup writes install progress to stderr on a host that is still installing
# the pin, and the receipt refuses a `rustc_version` that does not begin with "rustc " (see bd_021_week1_receipt.sh).
rustc "+$PIN" -Vv > "$W/rustc-vv.txt" 2> "$W/rustc-vv.err" || fail 3 toolchain "$S3" "rustc +$PIN -Vv failed" 5 '"toolchain_missing"'
cargo "+$PIN" -V > "$W/cargo-v.txt" 2> "$W/cargo-v.err" || fail 3 toolchain "$S3" "cargo +$PIN -V failed" 5 '"toolchain_missing"'
head -n 1 "$W/rustc-vv.txt" | grep -q '^rustc ' \
  || fail 3 toolchain "$S3" "rustc +$PIN -Vv output does not begin with 'rustc ': $(head -n 1 "$W/rustc-vv.txt")" 5 '"toolchain_output"'
HOST_TRIPLE=$(awk '/^host:/ {print $2}' "$W/rustc-vv.txt")
mkdir -p "$OUT"
open_steplog "$OUT/e2e-$LABEL-$HOST_TRIPLE.jsonl"

# ---- step 2: the checkout -------------------------------------------------------------------------------------------
S=$(date +%s)
FS_ABS=$(cd "$FSLEAF_FS_ROOT" 2>/dev/null && pwd) || fail 2 checkout "$S" "FSLEAF_FS_ROOT is not a readable directory" 5 '"input_unreadable"'
PREFIX_ARGS=()
[ -n "${FSLEAF_PIN_PREFIX:-}" ] && PREFIX_ARGS=(--pin-prefix "$FSLEAF_PIN_PREFIX")
"$XTASK" receipt fsleaf-checkout --fs-root "$FS_ABS" "${PREFIX_ARGS[@]}" > "$W/checkout.json" 2> "$W/checkout.err"
RC=$?
if [ "$RC" -ne 0 ]; then
  fail 2 checkout "$S" "$(redact < "$W/checkout.err" | head -c 600); facts: $(redact < "$W/checkout.json" | head -c 900)" "$RC" '"checkout_refused"'
fi
FS_COMMIT=$(sed -n 's/.*"fs":{"commit":"\([0-9a-f]*\)".*/\1/p' "$W/checkout.json")
[ "${#FS_COMMIT}" -eq 40 ] || fail 2 checkout "$S" "could not read the resolved commit" 8 '"revision_not_40_hex"'
logstep 2 checkout 0 "$S" "$(b3 "$W/checkout.json")" null "FrankenSim $FS_COMMIT clean and read-only; constellation at its pins: $(head -c 900 "$W/checkout.json")"
logstep 3 toolchain 0 "$S3" "$(b3 "$W/rustc-vv.txt")" null "$(head -1 "$W/rustc-vv.txt"); $(cat "$W/cargo-v.txt")"

# ---- step 4: one cargo test per crate -------------------------------------------------------------------------------
ROWS="$OUT/runs-$LABEL-$HOST_TRIPLE.jsonl"
[ -e "$ROWS" ] && fail 4 crate-runs "$(date +%s)" "$ROWS exists; a run is never rewritten" 2 '"exists"'
for c in $CRATES; do
  S=$(date +%s)
  LEFT=$(( DEADLINE - S ))
  if [ "$LEFT" -le 0 ]; then
    logstep 4 crate-run 4 "$S" "-" '"wall_budget_exhausted"' "the declared wall time ran out before $c; no row is written, so the receipt cannot verify" "$c"
    break
  fi
  CMD="cargo +$PIN test -p $c --locked"
  ( cd "$FS_ABS" && CARGO_TARGET_DIR="$FS_TARGET" CARGO_BUILD_JOBS="$FORL_JOB_CORES" RUST_TEST_THREADS="$FORL_JOB_CORES" \
      timeout -k 30 "$LEFT" cargo "+$PIN" test -p "$c" --locked ) > "$W/$c.raw.log" 2>&1
  RC=$?
  redact < "$W/$c.raw.log" > "$W/$c.log"
  END=$(date +%s)
  # A full disk is the host's failure, not the leaf's: refuse the run rather than record a Fail row for the crate.
  if [ "$RC" -ne 0 ] && grep -q 'No space left on device' "$W/$c.raw.log"; then
    mkdir -p "$OUT/logs" && cp "$W/$c.log" "$OUT/logs/$LABEL-$HOST_TRIPLE-$c-scratch-exhausted.log"
    fail 4 crate-run "$S" "$c: no space left under \$BUILD_SSD; the scratch volume, not the leaf, failed" 5 '"scratch_exhausted"'
  fi
  if ! "$XTASK" receipt fsleaf-row --crate "$c" --fs-commit "$FS_COMMIT" --triple "$HOST_TRIPLE" --command "$CMD" \
      --exit "$RC" --duration-s "$(( END - S ))" --log "$W/$c.log" --rustc-vv "$W/rustc-vv.txt" \
      --fs-lock "$FS_ABS/Cargo.lock" >> "$ROWS"; then
    fail 4 crate-run "$S" "fsleaf-row failed for $c" 2 '"row"'
  fi
  # Keep the redacted log beside the evidence, addressed by its digest; the row carries the same digest.
  mkdir -p "$OUT/logs"
  LB3=$(b3 "$W/$c.log")
  cp "$W/$c.log" "$OUT/logs/$LABEL-$HOST_TRIPLE-$c-$LB3.log"
  logstep 4 crate-run "$RC" "$S" "$LB3" null "$CMD: $(tail -n 1 "$ROWS" | sed -n 's/.*"failed":\([0-9]*\).*"passed":\([0-9]*\).*"test_binaries":\([0-9]*\).*/failed \1, passed \2, binaries \3/p')" "$c"
done

# ---- step 5: the core hash leaf ------------------------------------------------------------------------------------
S=$(date +%s)
LEAF=$(grep '"crate":"fs-blake3"' "$ROWS" | sed -n 's/.*"vector_tests_passed":\([0-9]*\).*/\1/p')
logstep 5 core-hash-leaf 0 "$S" "-" null "fs-blake3 vector tests passed: ${LEAF:-none}; the manifest reports core_hash_leaf as its own arm"

# ---- step 6: manifest, receipt and verifier -------------------------------------------------------------------------
S=$(date +%s)
# The checkout must still match its commit after the runs: a test that wrote into the sources would show here.
"$XTASK" receipt fsleaf-checkout --fs-root "$FS_ABS" "${PREFIX_ARGS[@]}" > "$W/checkout-after.json" 2> "$W/checkout-after.err"
RC=$?
if [ "$RC" -ne 0 ] || ! cmp -s "$W/checkout.json" "$W/checkout-after.json"; then
  fail 6 receipt "$S" "the checkout changed during the runs (exit $RC): $(redact < "$W/checkout-after.json" | head -c 600)" 8 '"tree_changed"'
fi
USED_KB=$(du -sk "$FS_TARGET" 2>/dev/null | awk '{print $1}')
cat > "$W/job.json" <<EOF
{"bead": "$BEAD", "command": "scripts/e2e/bd_028_fsleaf.sh", "script_blake3": "$(b3 scripts/e2e/bd_028_fsleaf.sh)", "candidate": "$LABEL", "budget": {"cores": $FORL_JOB_CORES, "mem_gb": $FORL_JOB_MEM_GB, "wall_min": $FORL_JOB_WALL_MIN, "scratch_gb": $FORL_JOB_SCRATCH_GB}, "crates": "$CRATES", "per_crate": "cargo +$PIN test -p <crate> --locked", "target_dir": "\$BUILD_SSD/build/bd028-fsleaf/$LABEL/target"}
EOF
cp "$W/job.json" "$OUT/job-$LABEL-$HOST_TRIPLE.json"
"$XTASK" receipt fsleaf-write --out-dir "$OUT" --rows "$ROWS" --checkout "$W/checkout.json" --label "$LABEL" \
  --reason "$FSLEAF_REASON" "${PREFIX_ARGS[@]}" --host-scope "$HOST_SCOPE" --host-label "$HOST_LABEL" \
  --forl-commit "$FORL_COMMIT" --scratch-used-bytes "$(( ${USED_KB:-0} * 1024 ))" --rustc-vv "$W/rustc-vv.txt" \
  --cargo-v "$W/cargo-v.txt" --fs-root "$FS_ABS" --job-manifest "$OUT/job-$LABEL-$HOST_TRIPLE.json" --ts-utc "$(utc)" \
  --verified-by "${FORL_VERIFIED_BY:-LocalSelfVerified}" > "$W/write.json" 2> "$W/write.err"
RC=$?
[ "$RC" -eq 0 ] || fail 6 receipt "$S" "fsleaf-write failed (exit $RC): $(redact < "$W/write.err" | head -c 600)" "$RC" '"write"'
MANIFEST="$OUT/manifest-$LABEL-$HOST_TRIPLE.json"
RECEIPT="$OUT/receipt-$LABEL-$HOST_TRIPLE.jsonl"
"$XTASK" receipt verify-fsleaf "$MANIFEST" "$RECEIPT" > "$OUT/verify-$LABEL-$HOST_TRIPLE.json" 2> "$W/verify.err"
RC=$?
VERDICT=$(sed -n 's/.*"verdict":"\([a-z]*\)".*/\1/p' "$W/write.json" | head -1)
if [ "$RC" -ne 0 ]; then
  fail 6 receipt "$S" "verify-fsleaf rejected the receipt (exit $RC): $(redact < "$W/verify.err" | head -c 600)" 8 '"verifier_rejected"'
fi
logstep 6 receipt 0 "$S" "$(b3 "$RECEIPT")" null "verdict $VERDICT; manifest $(b3 "$MANIFEST"); receipt $(b3 "$RECEIPT"); $(redact < "$W/write.json" | head -c 600)"
echo "bd_028_fsleaf: $LABEL on $HOST_TRIPLE: verdict $VERDICT; receipt $(b3 "$RECEIPT")" >&2
exit 0
