# RC-33.48: a naphtha's composition does not follow from its density well enough, and the blind forecast fails

A reformer makes its hydrogen from naphthenes, so a refinery that starts from crude has to know how much of its naphtha is paraffins, naphthenes and aromatics. Two laws from density and boiling range were tried on seven naphthas that had been read. The better one foretold cuts of three Kurdish crudes, and the forecast was posted ten seconds before their analyses were opened. **It misses six cuts by 15.81 volume points (root mean square), where 6.0 were allowed.** The rival, the nearest cuts of two Venezuelan crudes, misses by 17.95 and is beaten.

FORL gets no such law. It stands in the test `naphtha` alone.

Tested on 2026-12-24 (UTC) on aarch64 (Apple silicon), on a clean clone of commit `87edacba80f6f6e4230d7ec5d1019bb65bff3c59`. The whole workspace passed on x86-64 Linux on `b36d8ed`, which has the same code (3,077 tests, 0 failed). On aarch64 only this bead's own tests, the state file's and four of xtask's were run.

| Criterion | State | Where it is shown |
|---|---|---|
| The rule stands on the bead with a time before any composition number of the Kurdish paper was read, and the text says what had been seen | Met | The bead's description |
| The choice between the two laws, both scores and the 27 forecast shares are posted before the table is opened | Met: posted 05:15:21 UTC, opened 05:15:31 | The bead's first comment, `digest.txt` |
| The law refuses a density that no mixture of the three families can have at that boiling point, and a cut above 200 °C | Met, in the test. No crate has the law | `test_naphtha.txt` |
| A second calculation that shares no code with FORL gives the same shares, and the largest difference is stated | Met: at most 4.9e-5 volume points apart | `test_naphtha.txt` (`apart`), `second.txt` |
| The score follows the rule. A failure is reported as a failure | Met: it fails | `score.txt`, `test_naphtha.txt` |
| `docs/twin.md`, `CONTRACT.md` and the bridge plan say at what level the law stands, what it may be used for, and where the paper contradicts itself | Met: no level, and no use | `docs/twin.md`, "What is a crude's naphtha made of?"; `crates/forl-flowsheet/CONTRACT.md`; `docs/delivery/bridge_plan.md` |

## Numbers

| Root mean square miss in volume points | Seven that choose | Six Kurdish cuts, foretold | Two up to 80 °C | Four above |
|---|---|---|---|---|
| **Law B, the forecast** | 10.13 | **15.81, fails** | 22.30 | 11.23 |
| The nearest Venezuelan cuts | | 17.95 | 23.44 | 14.45 |
| Law A, not chosen | 13.21 | 12.09 | 15.54 | 9.93 |
| A line in the boiling point | 5.16 | 17.82 | 23.35 | 14.26 |

Eleven points moved from naphthenes to paraffins cool the four beds of the Asia-Pacific reformer by 219.3 K instead of 243.5 and take 8% off its hydrogen (`reformer.txt`).

## Changes to what was planned

- **`src/naphtha.rs` was not written.** The bead lists it. No unit may use a law that fails like this, so it is only in the test.
- **One choosing naphtha was misnamed** in the rule: it is the thesis's typical feedstock and not the reformer's own feed.
- **Four of 54 pure densities were misread before the forecast was posted.** They stand in the table as they were used, with the right values beside them. Set right, the forecast misses by 15.72. The posted one counts.
- **The rule held a crude's Watson factor constant below 93 °C,** although FORL has a measured shape for it. With that shape the law misses by 10.16. This was calculated once the answers were known.

## What this does not show

- **That no law can do it.** Two were tried. Law A, which lost on the choosing naphthas, did better on the judges and would have failed as well.
- **Cuts above 200 °C, cracked naphthas,** or a crude outside Venezuela and Kurdistan.
- **The Tawke crude.** Its three cuts list iso-paraffins without the normal ones and add up to 28, 66 and 63%. Their nine shares were foretold and not scored.
- **The densities of the judged cuts.** The paper prints two wide ones, and the rule works out the narrow ones from them.
