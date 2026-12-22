# RC-33.1: every named model against its publication

Commit `8e47fe8`, native aarch64 macOS, on a clean clone with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. On the same clone the whole
workspace passed (2,557 tests) and eight `xtask` lints exited 0. x86-64 was not run.

| Criterion | Where it is shown |
|---|---|
| Each named model has a verdict with a page, or `not confirmed` with the places tried | `crates/forl-unitops/CONTRACT.md`, "Where the named models come from": 22 rows. One, Polley 2002, is not confirmed |
| Each wrong constant is corrected with a test against a printed worked value, or renamed | `test_citations.txt`. Twelve models are compared with values that a publication prints. The decoking rule prints no worked value, so its equations and tables were computed by hand from the rule's text |
| Each model refuses outside the range that its publication states | The table's fourth column. `test_citations.txt` and `test_d86.txt` show the two ranges added here: the API's limits for the distillation curve and the film temperatures of the two fouling cards |

What was wrong and is replaced:

- **Methane from opening a coke drum.** The code held the equation that the EPA withdrew at the end of 2018, under the numbers of
  the present ones. With its default values it gave an eighteenth of today's figure for a 26 by 90 ft drum.
- **The D86 conversion** enforced none of the limits that the API prints with it.
- **The fouling cards** had no range at all.

Earlier work items had already replaced the coking correlation, the cracker's rate constants and the reformer's heats, which also
carried names whose publications say something else.

In the records, the build folder is written as `$CARGO_TARGET_DIR`. Nothing else was changed.

What this does not show:

- The original papers of Lee and Kesler (1975), Ebert and Panchal (1995) and Panchal (1999). Those models match later prints of them.
  The two prints of Panchal's deposition constant differ by 5%.
- Polley's form of 2002. Three later papers disagree about it, and the paper itself could not be opened.
- Kremser's equation has no printed value here. It agrees with a column solved tray by tray.
- That a model is right for a plant because it was copied correctly. Gary and Handwerk's coking rule matches its print and still
  misses three refineries by 10.0, 7.8 and 2.2 wt%.
- Units without a named model. Their curves come from the caller, and no publication stands behind the numbers in their examples.
