# Review · Term order and saturation

Reviewed main at `f3b4632` against the three ticket records pinned at `1e07b42`. The online strict plan walk verified the cited vector jobs and reports. The local Python runs of the record-tree and saturation suites passed all 79 tests. [Pinned CI](https://github.com/Berigny/pneuma/actions/runs/51448184441)

| Rule | Review |
|---|---|
| RULE-56-01 | The orders use counts or bounded integer co-occurrence comparisons, ending ties with the term id. Tests check input shuffles, the 8-record eligibility threshold, 128 retained terms, 16 per record and at most 120 pairs from one record. Synthetic sampling uses a seed; neither order reads it. |
| RULE-56-02 | Exhaustive tests on five terms and larger generated cases checked that adding an unranked suffix leaves existing branches in place. The checker rejects reorders and extensions past the bound. A recount can move records. Existing unranked terms receive the same treatment as terms first seen inside the window. |
| RULE-56-03 | Each record updates its own place and up to two ancestors. Exact fractions add back to the parent's totals, including the records held at the parent. Tests cover a 9-in-10 child, empty places and input order. |

The review exercised the claim's overturn conditions for reordering, bounds and moving an existing record. The order tests compare whole counts and check term ids remain positions only. The saturation tests reject floats and check the counts take no seed. The reported corpora, scoring and saturation floor are synthetic research inputs. New groups can wait until the following window, and the treatment of erasure and of a branch at different levels remains for the receiving tickets.

E46-T03 receives both candidate orders, the window rule, the tested bounds and failure cases. E30-T06 receives the order-change checker. Each handoff still needs acceptance in its receiving plan.
