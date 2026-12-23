#!/usr/bin/env bash
# Build and run the FrankenSim referee of RC-33.36. Usage: build.sh WORK FRANKENSIM_REPO ASUPERSYNC_REPO RUNS
# WORK must not exist yet. It gets FrankenSim at FORL's pinned revision and, beside it as FrankenSim's own manifests ask, the
# asupersync release that FORL pins as well. RUNS is tests/fixtures/plant/condenser_runs.tsv. The table goes to standard output.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
runs=$(cd "$(dirname "$4")" && pwd)/$(basename "$4")
mkdir "$1"
work=$(cd "$1" && pwd)
git clone -q --shared --no-checkout "$2" "$work/frankensim"
git -C "$work/frankensim" checkout -q --detach 3a08c110133de5a4a1ea29dd11e98ae9df349c22
git clone -q --shared --no-checkout "$3" "$work/asupersync"
git -C "$work/asupersync" checkout -q --detach v0.7.0
# A crate of its own inside FrankenSim's tree, like FrankenSim's apps, so that the tree's Cargo settings hold for it.
mkdir -p "$work/frankensim/apps/condenser-referee/src"
cp "$here/Cargo.toml" "$work/frankensim/apps/condenser-referee/"
cp "$here/main.rs" "$work/frankensim/apps/condenser-referee/src/"
cp "$work/frankensim/Cargo.lock" "$work/frankensim/apps/condenser-referee/"
cd "$work/frankensim/apps/condenser-referee"
CARGO_TARGET_DIR="$work/target" cargo run -q --release -- "$runs"
