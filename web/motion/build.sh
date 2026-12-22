#!/usr/bin/env bash
# Builds the 3D plant's physics to WebAssembly and collects it in motion/dist/. `build.sh test` runs its tests.
# Both compile on an rch worker; only the JavaScript glue is written on this machine. When a dsr host compiled
# the module instead, from the same commits, `build.sh pack <module.wasm>` writes the glue for that one.
set -euo pipefail
here=$PWD
cd "$(dirname "$0")/../.."
source web/motion/pins.sh
# The same settings as .cargo/config.toml here: cargo looks for that file from the repository's root, where rch starts it.
settings=(--locked --config 'env.FRANKENSIM_DEPGRAPH_SALT="frankensim-workspace-dev-v1"' --config 'target.wasm32-unknown-unknown.rustflags=["--cap-lints=warn","-Ctarget-feature=+simd128"]' --manifest-path web/motion/Cargo.toml)
export RCH_REQUIRE_REMOTE=1 RCH_BUILD_SLOTS=1 RCH_TEST_SLOTS=1
module=target/wasm32-unknown-unknown/release/forl_web_motion.wasm
case "${1:-}" in
  test) exec rch exec "${bind[@]}" -- cargo test -j 1 --release "${settings[@]}" ;;
  pack) module=$(cd "$here" && realpath "$2") ;;
  *) rch exec "${bind[@]}" -- cargo build -j 1 --release --target wasm32-unknown-unknown "${settings[@]}" ;;
esac
wasm-bindgen --target web --out-dir web/motion/dist "$module"
wasm-opt -O3 --all-features web/motion/dist/forl_web_motion_bg.wasm -o web/motion/dist/forl_web_motion_bg.wasm
ls -l web/motion/dist
