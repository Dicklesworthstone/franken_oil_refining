#!/usr/bin/env bash
# Builds the page's engine and the README example programs to WebAssembly, and collects them in engine/dist/.
# The compile runs on an rch worker; nothing is compiled on this machine. When a dsr host compiled the programs
# instead, from the same commit, `build.sh pack <directory>` collects them from there.
set -euo pipefail
here=$PWD
cd "$(dirname "$0")/../.."
if [ "${1:-}" = pack ]; then
  from=$(cd "$here" && realpath "$2")
else
  from=target/wasm32-wasip1/release
  RCH_REQUIRE_REMOTE=1 rch exec -- cargo build -j 1 --release --target wasm32-wasip1 --locked --manifest-path web/engine/Cargo.toml
fi
mkdir -p web/engine/dist
for name in forl-web assay_value crude_bids refinery_plan l0_conversion hydroprocessing_sulfur decided_dispatch coker_campaign concurrent_dispatch blend_recipe fcc_regenerator refinery_month; do
  install -m 644 "$from/$name.wasm" "web/engine/dist/$name.wasm"
done
ls -l web/engine/dist
