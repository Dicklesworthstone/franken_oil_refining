# BD-079, checked again before it closed

`NOTES.md` and `aarch64-apple-darwin/` tell of the run of 4 December 2026 on commit 907d955. That run no longer proves
today's registries: ADR-030 added nine human acts on 22 December, and the end-to-end script, which counted 54 rows, has
failed on main since then. Nobody noticed until an independent check on 30 December.

**The check.** An agent that had not written any of this read the plan with a parser of its own and compared it with both
registries: 27 of 27 classes and 36 of 36 acts, no difference. It found two criteria unmet: the script failed, and no
planted fixture broke DC-PRA's ceiling of A0. Commit 7cdd6c01 mends both, and adds a test that the typed values of
every class row say what the plan's words in the same row say. The same agent read the repair and found nothing that
stands in its way.

**The run on that commit** (x86-64, files `x86_64_*`): 20 tests ran and all passed; the script went through its five steps and ended with 0.

**What this does not show**

- The act HA-MOC-APPROVE says in the plan "site_policy; CA: per (n)". The typed field holds only `site_policy`; the words
  about California stand in `role_text`, and no program reads them.
- The test that compares typed values with the plan's words covers the class rows, and there the ceiling, the
  severity, the reversibility, the bands and the lane. For the 36 acts only `import_authority.py --check` does it.
- A registry that fails to load is refused as 902 with exit 5 inside the payload; `xtask lint registries` itself ends with 8.
- The aarch64 run is still the one of 4 December.
