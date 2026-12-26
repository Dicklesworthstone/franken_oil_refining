log:study
# RC-33.76, both holes closed

Results of commit `af75cfdc9099c4cc486cea1da3bf17572a0833ef`.

| Criterion | Found |
|---|---|
| Before, on RC-33.75's scripts | 91 of 126 plants accepted, by 47 of 59 scripts |
| After | 126 plants, 0 accepted |
| True tables | 59 scripts agree, 111 tables the same to the byte |
| The tool notices a mend taken out | yes, both plants of the pumps' script are accepted again |
| One digest on x86-64 Linux and aarch64 macOS | 4d25b37c8e7324c131ccfdd880c26c389e48028eef6a56e0b9a2890489f4f218 |
| Beside RC-33.75's day | 50 of 297,288 numbers moved in 19 hours, by at most 2.0 parts in 10^15 of the number; no row came or went |

All six criteria are met as written. Two Rust tests keep both holes shut before every push.
