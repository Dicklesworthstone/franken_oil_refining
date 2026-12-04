# BD-079 evidence

`aarch64-apple-darwin/` is `scripts/e2e/bd_079_decision_class_registries.sh` run on mac-mini (aarch64) in a fresh
clone of b5f08a0 with the BD-079 patch applied; the logs name that revision `b5f08a0…+bd079c`. The patch is commit
907d955 exactly: the staged diff of 907d955 was compared byte for byte with the patch before committing, and
`git diff b5f08a0 907d955` reproduces it.

All five steps pass: the shipped pair loads at M0 (epochs in `summary.json`); 21 planted fixtures refuse 902
`registry_load_rejected`, exit 5, with their declared lint id and row through `xtask lint registries` (`loader.jsonl`)
and through `load_authority` (`refusal.jsonl`); 6 `typed_parse_ok` fixtures load; `cargo test -p forl-registry --test
bd_079` passes 19 tests, including 10^4 mutations per registry with no panic and every error a 902 (`fuzz.jsonl`) and
10^4 round trips. `authority.jsonl` has one line per class and act row (role names only).

The same revision also passed on mac-mini: fmt; workspace check; clippy -D warnings on forl-registry and xtask; the
forl-registry suite (36); xtask bd_032 (19); forl-store bd_034_2_registry (7); `xtask lint registries` at WK0 and M0;
`xtask check-scope`; `xtask lint all --gate G-WS-01`. `xtask loc` exits 8 on the LOC budget (forl-registry 8916/8000,
xtask 20437/20000, and the pre-existing ceremony share), with no BUDGET-AMEND record (owner approval).

Self-run by the implementing agent; no independent verifier yet. x86-64: see BD-079's comments.
