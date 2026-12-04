//! BD-031 fixture for command-level xtask raisers: `xtask lint refusals` reads it with `syn`; it is never compiled.
//! The registry scopes 508 `check_licence_taint`, 509 `check_licence_no_fit` and 512 `check_licence_pack_refused`
//! to the `check-licence` command; 506 `scratch_store_designated` names xtask with no command.

mod archive_verify;
mod check_licence;
mod deps_lint;
