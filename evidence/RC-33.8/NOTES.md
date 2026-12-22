# RC-33.8: every number in the unit models says where it comes from

Commit `9678dc9`, native aarch64 macOS, on a clean clone. On the same clone the whole workspace passed (2,615 tests) and eight `xtask`
lints exited 0.

| Criterion | Where it is shown |
|---|---|
| A script lists every unlabelled default in the unit crates, and the list is empty | `labels.json`: `problems` is empty over 137 model files of `forl-unitops`, `forl-flowsheet` and `forl-tankage` and the 33 examples of the first two. `labels.txt` counts the labels by file |
| The script fails on a planted unlabelled default | The same record, `self_test`. `python3 scripts/plant/check_labels.py --self-test` plants a card with unlabelled numbers, two labels that are no labels, and an example without one |
| No text in the repository contradicts `docs/twin.md` | See below |

Count: 227 published, 22 fitted, 86 invented, 52 exact, 27 solver. `docs/twin.md` section 7 says where the invented ones are; 48 of
them are the reformer's severity card.

What was found and corrected:

- The audit table of RC-33.1 said that Smith's constants of 1959 matched a print. Nobody had read one. A thesis of 1971 prints them;
  all ten and the heat of reaction match, and `plant_reformer` now compares them. RC-33.1 and RC-33.4 carry a comment.
- Thirty paragraphs in the contracts of `forl-unitops` and `forl-flowsheet` said that their tests wait for a build host. Each test
  named there passes in the whole suite.
- Two comments pointed to an internal note, "RR6", as if it were a publication.
- `docs/twin.md` promised that this bead would put the published models into the plant networks. That is now RC-33.12.

Texts read against `docs/twin.md`: both contracts, the reformer paragraph of README, `web/TWIN.md`, and every line of the repository
outside `planning/` and `evidence/` that names Volk, Smith, Krane, Ali and Rohani, or a removed card.

What this does not show:

- That a label is true. `published` was compared with a print for the numbers in `tests/fixtures/plant/figures.tsv` and the audit table.
  RC-33.11 has an outsider repeat a sample.
- Integers. The script looks at numbers with a decimal point or an exponent, and at whole numbers in constants declared as `f64`.
- `forl-world`. Its models hold no such number today, and the script does not scan it. Its contract, those of `forl-tankage` and
  `forl-gym-contract`, and README still say in 49 places that tests are pending. They belong to other work, and the list is a comment
  on RC-15.
