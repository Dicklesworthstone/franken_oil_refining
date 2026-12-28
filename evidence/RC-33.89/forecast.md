# RC-33.89: what I expect

Written before the stamp of the rule and after the runs that its section "Seen before this rule was stamped" names. Judgments 1 to 3 are seen already, so what stands here for them is no forecast.

| Judgment | Expected | Why |
|---|---|---|
| 1, the site closes | holds, seen | At most 3.2e-8 on the draft, 1e-7 allowed. The named lines reach 0.086, 0.059 and 0.093 in 100, 0.1 allowed. The last one is near its limit |
| 2, the second calculation | holds, seen | Lines within 1e-9, exchangers within 3e-9, reboilers and condensers within 8e-9, 1e-6 allowed |
| 3, only what may move moves | holds, seen | On the commit the parent's day is the one with sha256 6109d543, if nothing that lands before this bead changes it |
| 4, the same bytes on x86-64 and aarch64 | holds, not seen | Only aarch64 has run. Every new law goes through FORL's own functions, as in the beads since RC-33.76. What could break it is a sum whose order the compiler may change, and Rust does not allow that |
| 5, the month | holds, not seen as a whole | The 172 settings ran on the draft and none was refused. The 8 settings with 9 catalysts and 3 inlet temperatures have not run, nor have the hundred months. If something fails it is a hot catalyst state at which a coil's 15 K are missed |

Told beside, not judged: FORL's deaerator takes 4.8 in 100 of its feed water as steam in the usual hour. INL's drawing is a design of its own, with another pressure and other condensate, so I expect its share to lie between 3 and 20 in 100. With INL's own states FORL's deaerator should come within 2 in 100 of the printed steam, because it is one balance of heat over published water. A larger miss would mean that I read the drawing's streams wrongly or that its water has a source that I have not seen.

What I know of that page: a program that cut out its words left one number uncovered, "5.000" beside the condensers of the turbines. It is logged in leads.md, and nothing here uses it.
