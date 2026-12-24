# RC-17: would the tests notice an error in the exact accounting?

Not always. Of 285 planted errors that could change a result, 64 went unnoticed by the tests of the time: 22.5%, and with 95% confidence at
most 26.9%. 63 of them are noticed now. The other one is named below, with the reason.

An error is one changed token in the source: `<` for `<=`, `+` for `-`, `1` for `2`. The places were drawn from a recorded seed before the
first run. Each change was compiled and tested alone, with the tests of its crate and of the crates that use it directly.

| Crate | Faults | Caught | Cannot matter | Unnoticed | Share | At most (95%) |
|---|---|---|---|---|---|---|
| `forl-balance` | 100 | 70 | 4 | 26 | 27.1% | 35.5% |
| `forl-stream` | 100 | 82 | 4 | 14 | 14.6% | 21.9% |
| `forl-tankage` | 100 | 69 | 7 | 24 | 25.8% | 34.3% |
| together | 300 | 221 | 15 | 64 | 22.5% | 26.9% |

The bound is one-sided and exact (Clopper-Pearson). The last row pools three samples of equal size, although the crates have 632, 499 and
255 places. This says nothing about any other crate, and nothing about physics. A test that notices a changed token can still expect a wrong number.

| Criterion | Where it is shown |
|---|---|
| Seed, sample and tool recorded before the first run, and the unchanged tree's own failures listed | `draw.json`, `order.csv`; `unchanged.json` is an empty list |
| The pilot's eight survivors | `pilot.csv` and the section below |
| A verdict for each of the 300 | `mutants.csv`: place, operator, verdict, the test that noticed, seconds. For the 79 that no test noticed also a class and the reason |
| Each real hole has a test that fails on the fault and passes on the original | `again.csv`: the same faults planted again in the code with the new tests. `tests.txt`: each of these tests passes on the original |
| The control, a flipped sign in the rounding of a split | `again.csv`, `transfer.rs` line 76. `children_of_a_split_are_fresh` notices it |

The sample was drawn and run on a draft of `90c2260` that is on no branch. In the three crates the two differ only in two lines of comment in a
test, and the script of `90c2260` makes the same draw. The new tests are in `8bf5b83`, `1522af1`, `cf31f54`, `4ade2d4`, `552360e` and `1abf224`.
`test_bd_376_realizability.txt` is the test record. `suite.txt` has the whole workspace at `8ef488b`, and after it what the tests added since
then can change.

**What the 64 were**

| Class | How many | |
|---|---|---|
| Real hole | 45 | Some input gives a wrong result, a wrong input is accepted, or a right one is refused |
| Bytes under a digest only | 13 | Two different things could share an identity, or a format could change without a trace |
| Refusal only | 6 | The step is refused under another number, at a later check or in other words. In one case the original refuses and the fault gives a sound answer |

The ones that would have hurt most:

- Three faults made the verifier accept a false proof that a mixture cannot exist.
- A product that breaks one of two limits would have passed.
- Material of another layout would have been relabelled as if it were this one.
- Calcium hydroxide could hold the atoms of something else, and the hydrolysis of calcium chloride ran in no test at all.
- A malformed request was refused under the number of another refusal, which sends an agent to the wrong remedy.
- A blend tank and a product tank, or two different rules, could have one identity.

**Asked again with the new tests**

58 faults were planted again first, in a draft of `4ade2d4`, and 57 were noticed. The other one met a test of mine that was too strict. It
failed on the unchanged code as well, so its verdict did not count. `4ade2d4` has another test in its place, and that one notices the fault.

Then came the four that I had classed as "refusal only". A test noticed `stream-85` and none noticed the others. `balance-3` got an assertion
for that reason (`552360e`).

An independent reader then went through every reason in `mutants.csv` and found three that did not hold. `stream-80` lets an outlet have a negative
share of the origins, which is a real hole. `tankage-36` and `tankage-55` I had called harmless, because no real grain is as light as one
femtogram. With a made-up table of weights one can be, and tests here use such tables. All three have a test since `1abf224`, and it notices them.
The table above counts them as unnoticed. The other 15 that cannot matter convinced the reader. The reader also saw that equal cases stood in
different classes, and I moved seven for that. This changes no total.

One has no test that notices it: `stream-38`. It is reached only within 1e-12 of the largest number that a binary64 holds. There the original
refuses to blend, and the fault gives a viscosity between those of the stocks.

**What the season's tests add**

`forl-world` uses `forl-tankage` directly and was asked about its faults in the first run. The 48 survivors from the other two crates were put
to its tests afterwards. They noticed 4 of the 40 that matter and none of the 8 that cannot (`mutants.csv`, column `forl_world`). All four
changed a digest that `large_plant_closes_and_makes_the_digests_on_record` holds. With them the shares are 25.0% for `forl-balance` (at most
33.3%) and 12.5% for `forl-stream` (at most 19.5%). A whole plant that closes its balance every hour is a weak check on code that it does
not run.

**The solver that checks its own answers**

The integer solver passes each conclusion to the public verifier before it returns it. The pilot asked whether that turns a fault into a
refusal instead of a wrong answer. Five of the solver faults in `pilot.csv` compile. By the messages of the failing tests, which the table does
not keep, three made the solver refuse with `InvalidWitness`, and two made it give up without an answer where there is one. None gave a wrong
answer. The 22 solver faults of the big sample were not read in this way. It is no protection against a fault in the verifier itself. Those
were the three false proofs above.

**The pilot's eight**

| Place then | Now |
|---|---|
| `solve.rs` 98, 129, 186 | Noticed by `a_third_element_excludes_a_mixture_that_two_elements_allow` and `a_bound_that_is_just_met_excludes_nothing`. One of the six changes does not compile |
| `trace.rs` 106 | Noticed by `ammonium_chloride_takes_one_ammonia_for_each_hydrogen_chloride` |
| `transfer.rs` 269, now 251 | Survived in `pilot.csv`, which ran before its test was written. Noticed since by `a_split_names_every_account_it_divides` (`again.csv`) |
| `availability.rs` 20, `farm.rs` 586, now 589, `model.rs` 400 | Bytes under a digest. Noticed by the digest list of `forl-world` |

**To know when reading the files**

- One fault never ended: `solve.rs` line 46, `%` for `/`. It counts as caught, by timeout.
- `draw.json` names the draft and the machine's default compiler, 1.103.0-nightly of 2026-12-22. The tests ran with the one this repository
  pins, 1.100.0-nightly of 2026-08-30. The tool names the right one since `aa8590a`.
- The last four rows of `again.csv` were planted one by one and have no seconds. The tool ran the others.
- `pilot.csv` does not say at which commit it ran.
- Nine of the 309 changes drawn did not compile. The next ones of the draw took their places.
- The classes are a judgement, first by the author of the tests and then by the independent reader. Where one of them was not sure, the fault
  counts as unnoticed.
- x86-64 Linux, shared with other work, so the seconds are rough.
