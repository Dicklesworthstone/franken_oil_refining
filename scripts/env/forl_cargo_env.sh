# shellcheck shell=sh
# CARGO_TARGET_DIR derived from $BUILD_SSD (plan §60.7, §72.2 rule 8; BD-021). POSIX sh.
#
#   . scripts/env/forl_cargo_env.sh        exports CARGO_TARGET_DIR, or returns 2 with a named refusal
#   sh scripts/env/forl_cargo_env.sh       prints the derived path, or exits 2 with a named refusal
#
# The derivation never falls back to a default path. It refuses when $BUILD_SSD is unset, empty, relative, missing,
# not a directory or not writable. `xtask target-dir` performs the same derivation; xtask/tests/bd_021.rs
# (`target_dir_from_build_ssd`) asserts that the two agree.

FORL_TARGET_SUBDIR="build/franken_oil_refining/target"

forl_target_dir() {
  _why="refusing to derive CARGO_TARGET_DIR; there is no fallback path (plan §60.7)"
  if [ "${BUILD_SSD+set}" != set ]; then
    echo "build_ssd_unset: \$BUILD_SSD is not set; $_why" >&2; return 2
  fi
  if [ -z "$BUILD_SSD" ]; then
    echo "build_ssd_empty: \$BUILD_SSD is empty; $_why" >&2; return 2
  fi
  case "$BUILD_SSD" in
    /*) ;;
    *) echo "build_ssd_not_absolute: \$BUILD_SSD=\"$BUILD_SSD\" is not absolute; $_why" >&2; return 2 ;;
  esac
  if [ ! -e "$BUILD_SSD" ]; then
    echo "build_ssd_missing: \$BUILD_SSD=\"$BUILD_SSD\" does not exist; $_why" >&2; return 2
  fi
  if [ ! -d "$BUILD_SSD" ]; then
    echo "build_ssd_not_a_directory: \$BUILD_SSD=\"$BUILD_SSD\" is not a directory; $_why" >&2; return 2
  fi
  if [ ! -w "$BUILD_SSD" ]; then
    echo "build_ssd_read_only: \$BUILD_SSD=\"$BUILD_SSD\" is read-only; $_why" >&2; return 2
  fi
  printf '%s\n' "${BUILD_SSD%/}/$FORL_TARGET_SUBDIR"
}

case "${0##*/}" in
  forl_cargo_env.sh)
    forl_target_dir || exit 2
    ;;
  *)
    if _forl_td=$(forl_target_dir); then
      CARGO_TARGET_DIR=$_forl_td
      export CARGO_TARGET_DIR
      unset _forl_td
    else
      unset _forl_td
      return 2 2>/dev/null || exit 2
    fi
    ;;
esac
