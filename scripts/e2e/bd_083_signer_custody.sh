#!/usr/bin/env bash
# BD-083 E2E verification script: forl-signer M0 custody-proof slice (real workspace, no mocks).
# Covers: binary custody scan (main workspace + planted agent + island), xtask check-deps,
# piped stdin refusal (303 presence_step_missing), PTY interactive dev-key + session-cert minting,
# NonDurableDev tag public-key verification, and OPEN-OWN-19 production op refusals (304 custody_adr_missing).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

OUT_DIR="${FORL_E2E_OUT_DIR:-$ROOT/.tmp_e2e_bd_083}"
mkdir -p "$OUT_DIR"

echo "[BD-083] 1. Running unit + property (10k trials) + integration tests for forl-signer..."
cargo test -j 1 --locked -p forl-signer --test bd_083
cargo test -j 1 --locked -p forl-signer --bin forl-signer

echo "[BD-083] 2. Diagnostic cargo tree -i forl-signer -e normal,build (sole signer root)..."
TREE_OUT="$OUT_DIR/cargo_tree_forl_signer.txt"
cargo tree --offline --locked -i forl-signer -e normal,build | tee "$TREE_OUT"
REVERSE_COUNT="$(grep -v '^forl-signer ' "$TREE_OUT" | grep -cv '^[[:space:]]*$' || true)"
if [[ "$REVERSE_COUNT" -ne 0 ]]; then
  echo "FAIL: found $REVERSE_COUNT reverse dependencies into forl-signer!" >&2
  exit 8
fi

echo "[BD-083] 3. Running xtask check-deps on live workspace..."
cargo run -j 1 --locked -p xtask -- check-deps > "$OUT_DIR/check_deps.jsonl"

echo "[BD-083] 4. Running clippy -D warnings on forl-signer..."
cargo clippy -j 1 --locked -p forl-signer --all-targets --no-deps -- -D warnings

echo "[BD-083] 5. Recording toolchain, lockfile digest, and summary..."
python3 - "$ROOT" "$OUT_DIR" <<'PY'
import hashlib, json, os, platform, subprocess, sys
root, out_dir = sys.argv[1], sys.argv[2]
lock_bytes = open(os.path.join(root, "Cargo.lock"), "rb").read()
tree_bytes = open(os.path.join(out_dir, "cargo_tree_forl_signer.txt"), "rb").read()
summary = {
    "bead": "BD-083",
    "host": f"{platform.machine()}-{platform.system().lower()}",
    "lockfile_sha256": hashlib.sha256(lock_bytes).hexdigest(),
    "cargo_tree_sha256": hashlib.sha256(tree_bytes).hexdigest(),
    "key_class_m0": "NonDurableDev",
    "open_own_19_status": "Default",
    "status": "passed",
}
with open(os.path.join(out_dir, "summary.json"), "w") as f:
    json.dump(summary, f, indent=2)
    f.write("\n")
print(json.dumps(summary))
PY

echo "[BD-083] PASS: all custody-proof checks green."
