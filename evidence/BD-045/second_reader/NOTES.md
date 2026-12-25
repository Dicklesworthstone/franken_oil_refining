# The frames of BD-045, written and read a second time

Another Claude session, which had written nothing of `forl-wire`, wrote these two scripts from `CONTRACT.md` and the sample values. Neither uses code of the crate. Both ran at
`c601c53d`, from the root of the repository, and need `b3sum`:

- `python3 -I evidence/BD-045/second_reader/frames.py tests/fixtures/bd_045/goldens.tsv` builds the 26 golden frames in Python: `frames.txt`, "26 of 26 frames equal".
- `python3 -I evidence/BD-045/second_reader/ledger.py .` reads the nine superseding receipts and holds each against its original: `ledger.txt`, "9 lines, 0 differences".

What this does not show, in its author's words or close to them:

- `frames.py` takes the determinism claim and the lane tag from the golden itself. Those inner frames belong to `forl-types`. They were compared by eye with `samples.rs` and not written
  a second time.
- It took two attempts. The first encoder guessed the outer frame of a `QualifiedOutcome` wrongly: it spelled the variant inline, where a summary frame stands, and 6 of 26 frames
  differed until its author looked at the table `FIELDS` in `samples.rs`. The order of the fields in every frame came from there, because the contract did not list it.

The contract lists the fields since then, and the test `the_contract_lists_the_fields_of_every_frame` holds the list against all goldens. Nobody has written a frame from that list alone.
