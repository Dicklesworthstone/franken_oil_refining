#!/usr/bin/env bash
# BD-021 end to end: the week-1 compile receipt on one native host. Run it once on native aarch64 and once on native
# x86-64. No mocks: the real toolchain, the real crates.io resolution and the real workspace.
#
# Steps (bead BD-021, "End-to-end scripts"):
#   1  $BUILD_SSD, the job budget (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN) and the source commit are
#      declared; CARGO_TARGET_DIR is derived from $BUILD_SSD (absent or refused: exit 2, 919 for the budget)
#   2  `rustc -Vv` and `cargo -V` under the pinned toolchain; the active channel is nightly-2026-08-31
#   3  `cargo build --workspace --locked`
#   4  `cargo metadata`: exactly one asupersync package id (xtask check one-asupersync); the id is logged
#   5  BLAKE3 of Cargo.lock is 64 lowercase hex
#   6  `cargo test -p xtask --test bd_021`; the unsafe-clause lint on the live workspace (exit 0) and on
#      tests/fixtures/bd_021/no_forbid/ (exit 8, crate named); the volume-path scan (exit 0)
#   7  evidence/BD-021/receipt-<host-triple>.jsonl (forl.receipt.v1, validated) and the step log
#      evidence/BD-021/e2e-<host-triple>.jsonl; the receipt digest is printed
#
# Required environment:
#   BUILD_SSD                                              the build volume (CARGO_TARGET_DIR is derived from it)
#   FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN     the declared job budget (§72.2 rule 8)
#   FORL_SOURCE_COMMIT    the 40-hex commit of the tree, when the tree is not a git work tree (e.g. an rch worker)
# Optional: FORL_HOST_LABEL (a host name for the log), FORL_HOST_SCOPE (default "native"), FORL_BD021_OUT
#   (default evidence/BD-021).
# Exits: 0 pass; 2 refused before work; otherwise the number of the failed step (3-7), with the step named on stderr.
# The step log and receipt never record an absolute path: $BUILD_SSD's value is withheld.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

BEAD=BD-021
OUT=${FORL_BD021_OUT:-evidence/BD-021}
PIN=nightly-2026-08-31
T0=$(date +%s)
HOST_TRIPLE=unknown
HOST_SCOPE=${FORL_HOST_SCOPE:-native}
HOST_LABEL=${FORL_HOST_LABEL:-$(hostname -s 2>/dev/null || echo unknown)}
STEPLOG=""
PENDING=""
W=""
INPUTS_JSON="{}"

utc() { date -u +%Y-%m-%dT%H:%M:%SZ; }

# JSON string escaping for the few free-text values the log carries.
jstr() { printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' | tr '\n\t' '  '; }

b3() { if [ -x "${XTASK:-}" ]; then "$XTASK" digest "$1" | cut -d' ' -f1; else echo "-"; fi; }

inputs_json() {
  INPUTS_JSON="{\"Cargo.lock\": \"$(b3 Cargo.lock)\", \"Cargo.toml\": \"$(b3 Cargo.toml)\", \"rust-toolchain.toml\": \"$(b3 rust-toolchain.toml)\"}"
}

# logstep STEP NAME EXIT START OUTPUT_DIGEST REFUSAL DETAIL
logstep() {
  local line
  line=$(printf '{"bead": "%s", "detail": "%s", "duration_s": %s, "exit": %s, "host": {"label": "%s", "scope": "%s", "triple": "%s"}, "inputs": %s, "log_profile": "e2e", "name": "%s", "output_digest": "%s", "refusal": %s, "step": %s, "test": "scripts/e2e/bd_021_week1_receipt.sh", "ts_utc": "%s"}' \
    "$BEAD" "$(jstr "$7")" "$(( $(date +%s) - $4 ))" "$3" "$(jstr "$HOST_LABEL")" "$HOST_SCOPE" "$HOST_TRIPLE" \
    "$INPUTS_JSON" "$2" "$5" "$6" "$1" "$(utc)")
  echo "$line" >&2
  if [ -n "$STEPLOG" ]; then echo "$line" >> "$STEPLOG"; else PENDING="$PENDING$line
"; fi
}

fail() { # fail STEP NAME START DETAIL [EXIT]
  local code=${5:-$1}
  logstep "$1" "$2" "$code" "$3" "-" null "$4"
  echo "bd_021_week1_receipt: step $1 ($2) failed: $4" >&2
  keep_failure_logs "$1"
  exit "$code"
}

# On failure, keep the tail of every step log in $OUT, so a remote run can be diagnosed from the synced evidence
# alone. The checkout path (rch mirrors the dispatcher's path on a worker) and the $BUILD_SSD value are redacted.
keep_failure_logs() {
  [ -n "$W" ] && [ -d "$W" ] || return 0
  local dest="$OUT/fail-$HOST_TRIPLE-step$1.txt" f
  mkdir -p "$OUT" || return 0
  for f in "$W"/*.log "$W"/*.err; do
    [ -f "$f" ] || continue
    printf '==== %s (last 200 lines)\n' "$(basename "$f")"
    tail -n 200 "$f"
  done | sed -e "s|$(pwd)|.|g" -e "s|${BUILD_SSD:-/nonexistent-build-ssd}|\$BUILD_SSD|g" >> "$dest"
}

# Wall-time bound from the declared budget, checked after every step.
wall_check() {
  local used=$(( $(date +%s) - T0 ))
  if [ "$used" -gt "$WALL_S" ]; then
    fail "$1" "$2" "$3" "wall budget exceeded: ${used}s > ${WALL_S}s declared" "$1"
  fi
}

# ---- step 1: declarations ------------------------------------------------------------------------------------------
S=$(date +%s)
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    logstep 1 declarations 2 "$S" "-" '"919 job_budget_undeclared"' "$v is not set"
    echo "bd_021_week1_receipt: 919 job_budget_undeclared: declare FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN" >&2
    exit 2
  fi
done
WALL_S=$(awk -v m="$FORL_JOB_WALL_MIN" 'BEGIN { printf "%d", m * 60 }')
if ! TD=$(sh scripts/env/forl_cargo_env.sh); then
  logstep 1 declarations 2 "$S" "-" '"build_ssd"' "CARGO_TARGET_DIR cannot be derived from BUILD_SSD"
  exit 2
fi
export CARGO_TARGET_DIR=$TD
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  COMMIT=$(git rev-parse HEAD)
  if [ -n "$(git status --porcelain -- Cargo.toml Cargo.lock rust-toolchain.toml crates xtask scripts/env \
        scripts/e2e/bd_021_week1_receipt.sh tests/fixtures/bd_021)" ]; then
    logstep 1 declarations 2 "$S" "-" '"dirty_source"' "the source tree differs from HEAD; commit first"
    exit 2
  fi
  SRC_HOW="git work tree, clean"
else
  COMMIT=${FORL_SOURCE_COMMIT:-}
  SRC_HOW="FORL_SOURCE_COMMIT (no git work tree; verify transcript_or_input_root against the commit)"
fi
if ! printf '%s' "$COMMIT" | grep -Eq '^[0-9a-f]{40}$'; then
  logstep 1 declarations 2 "$S" "-" '"source_commit"' "no 40-hex source commit (set FORL_SOURCE_COMMIT)"
  exit 2
fi
W="$CARGO_TARGET_DIR/bd_021_e2e/run-$(date -u +%Y%m%dT%H%M%SZ)-$$"
mkdir -p "$W" "$OUT" || fail 1 declarations "$S" "cannot create the work or output directory" 2
logstep 1 declarations 0 "$S" "-" null "budget cores=$FORL_JOB_CORES mem_gb=$FORL_JOB_MEM_GB wall_min=$FORL_JOB_WALL_MIN; BUILD_SSD set (value withheld); target dir \$BUILD_SSD/build/franken_oil_refining/target; source $COMMIT via $SRC_HOW"

# ---- step 2: toolchain ---------------------------------------------------------------------------------------------
S=$(date +%s)
# Only stdout is `rustc -Vv` verbatim. On a host that has not installed the pin yet (a fresh CI runner), rustup writes
# its install progress ("info: syncing channel updates ...") to stderr; captured with 2>&1 it led the file, and the
# receipt correctly refused it at step 7 (GitHub run 46552406065, 2026-12-01).
rustc -Vv > "$W/rustc-vv.txt" 2> "$W/rustc-vv.err" || fail 2 toolchain "$S" "rustc -Vv failed: $(tail -n 3 "$W/rustc-vv.err")"
cargo -V > "$W/cargo-v.txt" 2> "$W/cargo-v.err" || fail 2 toolchain "$S" "cargo -V failed: $(tail -n 3 "$W/cargo-v.err")"
head -n 1 "$W/rustc-vv.txt" | grep -q '^rustc ' \
  || fail 2 toolchain "$S" "rustc -Vv output does not begin with 'rustc ': $(head -n 1 "$W/rustc-vv.txt")"
head -n 1 "$W/cargo-v.txt" | grep -q '^cargo ' \
  || fail 2 toolchain "$S" "cargo -V output does not begin with 'cargo ': $(head -n 1 "$W/cargo-v.txt")"
HOST_TRIPLE=$(sed -n 's/^host: //p' "$W/rustc-vv.txt")
ACTIVE=$(rustup show active-toolchain 2>/dev/null | awk 'NR==1 {print $1}')
case "$ACTIVE" in
  "$PIN"|"$PIN"-*) ;;
  *) fail 2 toolchain "$S" "active toolchain '$ACTIVE' is not $PIN" ;;
esac
STEPLOG="$OUT/e2e-$HOST_TRIPLE.jsonl"
printf "%b" "$PENDING" >> "$STEPLOG"
PENDING=""
CHANNEL=$PIN
logstep 2 toolchain 0 "$S" "-" null "active $ACTIVE; $(head -1 "$W/rustc-vv.txt"); $(cat "$W/cargo-v.txt")"
wall_check 2 toolchain "$S"

# ---- step 3: build -------------------------------------------------------------------------------------------------
S=$(date +%s)
cargo build --workspace --locked -j "$FORL_JOB_CORES" > "$W/build.log" 2>&1 \
  || fail 3 build "$S" "cargo build --workspace failed; see the build log on the host"
XTASK="$CARGO_TARGET_DIR/debug/xtask"
[ -x "$XTASK" ] || fail 3 build "$S" "the xtask binary is missing after the build"
inputs_json
logstep 3 build 0 "$S" "$(b3 "$W/build.log")" null "cargo build --workspace --locked"
wall_check 3 build "$S"

# ---- step 4: one asupersync id ------------------------------------------------------------------------------------
S=$(date +%s)
cargo metadata --format-version 1 --locked > "$W/metadata.json" 2> "$W/metadata.err" \
  || fail 4 metadata "$S" "cargo metadata failed"
"$XTASK" check one-asupersync --metadata "$W/metadata.json" > "$W/one_id.json" 2> "$W/one_id.err"
rc=$?
ID=$(sed -n 's/.*"id":"\([^"]*\)".*/\1/p' "$W/one_id.json")
[ "$rc" -eq 0 ] || fail 4 metadata "$S" "one-asupersync check exit $rc: $(cat "$W/one_id.err")"
logstep 4 metadata 0 "$S" "$(b3 "$W/metadata.json")" null "one asupersync package id: $ID"
wall_check 4 metadata "$S"

# ---- step 5: lockfile digest --------------------------------------------------------------------------------------
S=$(date +%s)
LOCK_B3=$(b3 Cargo.lock)
printf '%s' "$LOCK_B3" | grep -Eq '^[0-9a-f]{64}$' || fail 5 lockfile "$S" "Cargo.lock BLAKE3 is not 64 lowercase hex: $LOCK_B3"
logstep 5 lockfile 0 "$S" "$LOCK_B3" null "Cargo.lock BLAKE3"
wall_check 5 lockfile "$S"

# ---- step 6: tests and lints --------------------------------------------------------------------------------------
S=$(date +%s)
cargo test -p xtask --test bd_021 --locked -j "$FORL_JOB_CORES" -- --test-threads "$FORL_JOB_CORES" \
  > "$W/test_bd_021.log" 2>&1
rc=$?
[ "$rc" -eq 0 ] || fail 6 tests "$S" "cargo test -p xtask --test bd_021 exit $rc"
grep -q "test result: ok. 11 passed" "$W/test_bd_021.log" || fail 6 tests "$S" "bd_021 did not report 11 passed"
"$XTASK" lint unsafe > "$W/lint_live.json" 2> "$W/lint_live.err"
rc=$?
[ "$rc" -eq 0 ] || fail 6 tests "$S" "xtask lint unsafe on the live workspace exit $rc: $(cat "$W/lint_live.err")"
"$XTASK" lint unsafe --root tests/fixtures/bd_021/no_forbid > "$W/lint_no_forbid.json" 2> "$W/lint_no_forbid.err"
rc=$?
[ "$rc" -eq 8 ] || fail 6 tests "$S" "xtask lint unsafe on no_forbid exit $rc (want 8)"
grep -q '"crate":"forl-noforbid"' "$W/lint_no_forbid.json" || fail 6 tests "$S" "the planted crate is not named"
"$XTASK" scan volume-paths > "$W/volume_scan.json" 2> "$W/volume_scan.err"
rc=$?
[ "$rc" -eq 0 ] || fail 6 tests "$S" "volume-path scan exit $rc: $(head -3 "$W/volume_scan.err")"
logstep 6 tests 0 "$S" "$(b3 "$W/test_bd_021.log")" null "bd_021 11 passed; lint unsafe live 0, no_forbid 8 (forl-noforbid named); volume scan 0"
wall_check 6 tests "$S"

# ---- step 7: receipt -----------------------------------------------------------------------------------------------
S=$(date +%s)
cat > "$W/job_manifest.json" <<EOF
{"bead": "$BEAD", "command": "scripts/e2e/bd_021_week1_receipt.sh", "script_blake3": "$(b3 scripts/e2e/bd_021_week1_receipt.sh)", "budget": {"cores": $FORL_JOB_CORES, "mem_gb": $FORL_JOB_MEM_GB, "wall_min": $FORL_JOB_WALL_MIN}, "steps": ["declarations", "toolchain", "build", "metadata", "lockfile", "tests", "receipt"], "cargo": ["build --workspace --locked", "metadata --format-version 1 --locked", "test -p xtask --test bd_021 --locked"], "target_dir": "\$BUILD_SSD/build/franken_oil_refining/target"}
EOF
RECEIPT="$OUT/receipt-$HOST_TRIPLE.jsonl"
"$XTASK" receipt write --out "$RECEIPT" --root . --bead "$BEAD" --ts-utc "$(utc)" \
  --rustc-vv "$W/rustc-vv.txt" --cargo-v "$W/cargo-v.txt" --channel "$CHANNEL" --profile dev \
  --source-commit "$COMMIT" --job-manifest "$W/job_manifest.json" --host-scope "$HOST_SCOPE" \
  --host-label "$HOST_LABEL" --result pass --verified-by LocalSelfVerified \
  --input Cargo.lock=Cargo.lock --input Cargo.toml=Cargo.toml --input rust-toolchain.toml=rust-toolchain.toml \
  --artifact build_log="$W/build.log" --artifact metadata_json="$W/metadata.json" \
  --artifact one_asupersync_report="$W/one_id.json" --artifact test_bd_021_output="$W/test_bd_021.log" \
  --artifact lint_unsafe_live="$W/lint_live.json" --artifact lint_unsafe_no_forbid="$W/lint_no_forbid.json" \
  --artifact volume_scan="$W/volume_scan.json" --artifact job_manifest="$W/job_manifest.json" \
  --artifact xtask_binary="$XTASK" \
  --note "week-1 compile receipt: the skeleton is built; not a G-SUB-RESOLVE qualification (BD-281)" \
  --note "source: $SRC_HOW" > "$W/receipt_write.json" 2> "$W/receipt_write.err"
rc=$?
[ "$rc" -eq 0 ] || fail 7 receipt "$S" "receipt write exit $rc: $(cat "$W/receipt_write.err")"
"$XTASK" receipt validate "$RECEIPT" > /dev/null 2> "$W/receipt_validate.err" \
  || fail 7 receipt "$S" "the receipt file does not validate: $(head -3 "$W/receipt_validate.err")"
cp "$W/one_id.json" "$OUT/one_asupersync-$HOST_TRIPLE.json"
cp "$W/lint_no_forbid.json" "$OUT/lint_no_forbid-$HOST_TRIPLE.json"
RB3=$(b3 "$RECEIPT")
logstep 7 receipt 0 "$S" "$RB3" null "receipt $RECEIPT (file blake3 $RB3); lockfile $LOCK_B3"
echo "receipt $RECEIPT blake3 $RB3"
exit 0
