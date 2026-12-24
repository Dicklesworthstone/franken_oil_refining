# RC-18.2: a record is digested while it is written

Code: `2b0dafd911db7cb6b35a61aad400e5f480f068bb` and its repair `1632bdf505791563370fdae6e747d5b84d8c6a4a`. Before it: `e40ed9a`, which collected
each record in a vector and digested it after. x86-64 Linux, 128 threads, shared with other work, in clones of their own. The script that measures
was still a draft then and not committed.

**The buffers no longer grow. An hour is not faster for it, and at full size it takes 3% longer.**

| Criterion | Where it is shown |
|---|---|
| The digest list is identical at three sizes | `digests.csv` has no row: none gone, none new, from the vector to the first writer, from the first to the final one, and from the vector to the final one |
| The pinned digests in `forl-types` are unchanged and the 35 official BLAKE3 vectors pass | `golden_codec_vectors_are_pinned`, `golden_stamp_vectors_are_pinned` and `all_official_unkeyed_blake3_vectors_and_streaming_boundaries`. No commit of this bead touches their files. The whole workspace passed at `867711b`: 3,071 tests, none failed (`evidence/RC-18.1/suite.txt`). That is `6364823` before it was moved onto a later parent. The two differ in evidence, documents and the tracker, not in code. |
| Vector growth under 2% of an hour | `vector_growth.csv`: 0.9%, 0.6% and 0.4% on the small, middle and large plant. With 95% confidence at most 1.2%, 1.2% and 0.9% |
| One implementation of the canonical format | `write_field` in `crates/forl-types/src/codec.rs`. `Encoder` and `DigestEncoder` both call it, and no other Rust code writes a length in front of a field. `scripts/archive/forl_archive.py` has a copy in Python for one identifier. It is older than this bead and stays |

`test_rc_18_digest_writer.txt` is the test record: 5 of 5 passed. Random nested records, records that end at 1,023, 1,024 and 1,025 bytes, and
records cut at every edge of the held bytes have the same digest both ways.

**An hour of the plant, before and after**

Requests to the allocator in one hour, month 1 (`allocations.csv`):

| Plant | Requests | Buffers that grew | Bytes asked for |
|---|---|---|---|
| small | 793 to 678 | 63 to 18 | 261,130 to 196,746 |
| middle | 972 to 861 | 78 to 18 | 405,277 to 319,741 |
| large | 10,853 to 7,261 | 164 to 54 | 3,195,085 to 1,846,805 |

The after column is the final writer at `1632bdf`, so RC-18.4 is in it. That step alone changed none of these numbers in month 1.

Microseconds, median of the rounds in turns (`times.csv`):

| Plant | Month | The vector | The final writer | Times as fast |
|---|---|---|---|---|
| small | 1 | 362 | 360 | 1.01 |
| small | 12 | 756 | 755 | 1.00 |
| middle | 1 | 838 | 830 | 1.01 |
| middle | 12 | 1,229 | 1,221 | 1.01 |
| large | 1 | 5,796 | 5,948 | 0.97 |
| large | 12 | 6,203 | 6,383 | 0.97 |

These six come from a draft that puts only the final writer on `e40ed9a`. The bead expected about 15% from vector growth. Most of that was gone
before this bead began: since `c510b9e` (RC-11.2) `Encoder` starts with room for 256 bytes, and RC-18.1 and RC-18.3 removed most of the digests.

**The first version made it slower**

`2b0dafd` was on `main` for part of a day. With it an hour took 3% to 14% longer than with the vector. My first explanation, the many small calls to
the hasher, was half of it. `one_digest.csv` has the other half. One digest, writer against vector, for records with 0 to 500 recipients:

| Version | Time against the vector |
|---|---|
| as first pushed | 1.14 to 1.38 |
| held bytes, a hasher from the start | 1.02 to 1.18 |
| held bytes, a hasher only when needed | 1.01 to 1.16 |
| the same, with the rare path set apart: `1632bdf` | 0.95 to 1.02 |
| a vector with room for 512 bytes from the start | 0.94 to 1.01 |

A hasher keeps 1.7 KB, and that was moved about with every record. Most records are shorter than 200 bytes and never need one before their end. The
last row is as good as the writer. A vector that starts with more room would have given the same speed with less code.

**What this does not show**

- The design asks to measure two ways for nested records, a counting pass and one reused buffer. Neither was measured. The nested records of
  `forl-gym-contract` are not part of a settled hour and still use `Encoder`. The one nested record of an hour, the traces of a stream, is collected
  in a buffer of its own.
- The drafts and small programs behind `one_digest.csv` and the six rows of `times.csv` above are not in the repository. The numbers can be read
  here but not made again from `main`.
- About 40 places use the writer. The others, outside the hour, still collect their bytes first.
- `vector_growth.csv` counts where a debugger found the program at random moments: 5,000 for the small plant with the final writer, 1,000 for every
  other row.
- aarch64 was not timed. The digests on record are the same there, as RC-04 shows for README's examples.
