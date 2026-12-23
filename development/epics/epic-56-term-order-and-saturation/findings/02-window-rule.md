# Finding 02 · A change of order inside a measuring window

- **Kind** A rule with its checker, an every-case test and a synthetic run. Nothing here is a decision or a shipped rule: [E46-T03](../../epic-46-category-experiments/tickets/E46-T03-branch-study.md) compares and [E30-T06](../../epic-30-categories/tickets/E30-T06-record-tree.md) builds.
- **Checked** 2026-12-23, by hand on one Mac with Python 3.13.3, on a branch cut from `0c452a0`. A check run by hand supports nothing until CI passes.
- **Bears on** [E56-T02](../tickets/E56-T02-window-rule.md) and RULE-56-02; an input to E46-T03 and E30-T06. It builds on [finding 01](01-bounded-orders.md).

Design section 8 holds one order throughout a measuring window, "so a new record cannot move the branches a saturation mark counts". The third audit adds a rule for terms that turn up inside the window: put them after every ranked term. This finding gives the checker for that rule, shows on every case of a small tree that such a change moves no record between existing branches, and measures it against a recount on the corpus of finding 01.

In short: extending the order moved 0 of 120 and 0 of 1,200 records, for both candidate orders. Recounting moved 64 of 120 by frequency and 21 of 120 by score, and 97 and 65 of 1,200. In one of the four runs a recount alone turned the mark from clear to saturated. The rule has a price, which section 5 measures: a group that first appears inside a window gets no branch of its own until the next window.

The code is in `tools/ref/record_tree.py`, under "A change of order inside a measuring window", and its tests are in `tools/ref/tests/test_record_tree.py`.

## 1. The rule and its checker

Inside a measuring window an order may change in one way only: **the new order begins with the whole old order.** Every ranked term keeps its position, and any new term comes after all of them. Anything else is a new order, to be taken only between windows as a logged change of rule version.

`check_change(old, new)` answers with a verdict and a reason:

| Verdict | Reason | When |
|---|---|---|
| Allowed | `same` | The two orders are equal |
| Allowed | `extended` | The new order is the old one with terms added after it |
| Refused | `term-dropped` | A ranked term is missing from the new order |
| Refused | `term-moved` | Two ranked terms changed places |
| Refused | `term-put-before` | A new term sits before a ranked one |
| Refused | `repeated-term` | The new order names a term twice |
| Refused | `past-the-limit` | The new order ranks more than 128 terms |

`extend(old, recounted)` builds the one allowed change: the old order, then each term it does not rank, in the order a recount of the same named rule gives them, up to 128 terms in all. So the new terms are ordered among themselves by the rule the window began with, with the same ties. Past the limit nothing more is added, and a term that finds no room waits for the next window. A term the recount no longer ranks keeps its position.

The audit's rule speaks of terms first seen inside the window. As built it is wider, and has to be: a term seen before the window in fewer than 8 records, which becomes eligible inside it, is also unranked at the start and also goes to the end.

## 2. Why an extension moves nothing

A record's path is its first three ranked terms (finding 01, section 1). New terms rank after every old one, so:

- a record with three or more old ranked terms reads the same three, and its path is unchanged;
- a record with fewer reads the same ones first and then new ones. It stays in every branch it was in and goes deeper, into a branch that did not exist.

`moved(records, old, new)` counts by this meaning. The existing branches are those of the tree under the old order. A record has moved when the set of existing branches it is in differs under the new order: it left one, or joined one it was not in. Going deeper into a branch that did not exist is not a move.

## 3. Every case of a tree on five terms read three deep

The test takes five terms and enumerates everything:

- every order of every subset of the five terms: 326 old orders;
- every extension of each by the terms it does not rank, in every order: 1,631 pairs of an old order and a new one, the unchanged order among them;
- every record, one for each of the 32 sets of the five terms, the empty record among them.

Over the 52,192 pairings of a case and a record, no record moved. In 5,520 the record already had three ranked terms and its path stayed exactly as it was. In 31,000 the record had fewer ranked terms than the tree reads and went deeper, by new terms only: these are the records the rule may split further. In the other 15,672 nothing changed.

The tree of all 32 records stands for every tree on these terms. It has every branch any such tree can have, and whether a record is in a branch depends on that record's terms alone, so if no record moves in it none moves in a tree of any of those records, however many of each. The test also checks this outright on three terms, over all 256 sets of the 8 possible records.

The checker is exact on these cases. Of the 106,276 ordered pairs of orders it allows 1,631, the extensions, and refuses 104,645. In every refused pair some record of the 32 moves. So it refuses nothing harmless here: each change it refuses can move a record.

## 4. Larger cases

A property test with seed 5630 runs 300 cases: 40 terms, a tree read 1 to 5 deep, an old order of 0 to 25 terms, an extension by a drawn number of the others, and 80 records of 0 to 8 terms. In every case the checker allows the extension, no record moves, and every branch of the old tree holds exactly the records it held. In each case with an old order of two or more terms, three other changes are tried: two ranked terms swapped, a ranked term dropped, and a new term put first. The checker refuses each with its reason, and a record added to show the move does move.

## 5. The run on the corpus

Two windows, each made by the generator of finding 01 with fixed seeds. The records before the window have the shape of `plain` and of `mixed`, built with room for one more group's words. The records gained inside the window are skewed: most are more of the first group, and the others are of a group whose words no earlier record holds.

| Window | Before, seed | Records before | Gained, seed | Records gained | Terms ranked at the start | New terms eligible by the end |
|---|---|---|---|---|---|---|
| `plain` | 5621 | 120 in four groups | 5622 | 60: 48 of the first group, 12 of a new one | 37 | 9 |
| `mixed` | 5623 | 1,200 in six groups | 5624 | 120: 100 of the first group, 20 of a new one | 104 | 5 |

For each candidate, the order is taken at the window's start and then, at its end, held as it was, extended by the rule, or recounted over all the records. This run has no replies and no levels of a grade, so a gained record adds something only by beginning a branch. The mark starts clear, and the floor is 20 gained records, a stand-in (section 9).

| Window | Order at the start | At the end | Allowed | Terms ranked | Base records moved | Gained | Began a branch, any level | Branches begun | Added nothing | Mark | Began a first-level branch | Added nothing | Mark | New group in one branch |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| plain | fewest-records-first/0 | held | yes: same | 37 | 0 of 120 | 60 | 33 | 52 | 27 | clear | 4 | 56 | saturated | 0 of 12 |
| plain | fewest-records-first/0 | extended | yes: extended | 46 | 0 of 120 | 60 | 33 | 58 | 27 | clear | 4 | 56 | saturated | 0 of 12 |
| plain | fewest-records-first/0 | recounted | no: term-moved | 46 | 64 of 120 | 60 | 50 | 81 | 10 | clear | 3 | 57 | saturated | 8 of 12 |
| plain | co-occurrence/0 | held | yes: same | 37 | 0 of 120 | 60 | 21 | 35 | 39 | clear | 6 | 54 | saturated | 8 of 12 |
| plain | co-occurrence/0 | extended | yes: extended | 46 | 0 of 120 | 60 | 22 | 41 | 38 | clear | 6 | 54 | saturated | 8 of 12 |
| plain | co-occurrence/0 | recounted | no: term-moved | 46 | 21 of 120 | 60 | 19 | 29 | 41 | saturated | 4 | 56 | saturated | 10 of 12 |
| mixed | fewest-records-first/0 | held | yes: same | 104 | 0 of 1200 | 120 | 47 | 60 | 73 | clear | 0 | 120 | saturated | 0 of 20 |
| mixed | fewest-records-first/0 | extended | yes: extended | 109 | 0 of 1200 | 120 | 54 | 70 | 66 | clear | 1 | 119 | saturated | 0 of 20 |
| mixed | fewest-records-first/0 | recounted | no: term-moved | 109 | 97 of 1200 | 120 | 55 | 73 | 65 | clear | 3 | 117 | saturated | 8 of 20 |
| mixed | co-occurrence/0 | held | yes: same | 104 | 0 of 1200 | 120 | 26 | 35 | 94 | saturated | 1 | 119 | saturated | 0 of 20 |
| mixed | co-occurrence/0 | extended | yes: extended | 109 | 0 of 1200 | 120 | 33 | 44 | 87 | saturated | 2 | 118 | saturated | 0 of 20 |
| mixed | co-occurrence/0 | recounted | no: term-moved | 109 | 65 of 1200 | 120 | 28 | 44 | 92 | saturated | 4 | 116 | saturated | 14 of 20 |

- **Records moved.** Held and extended: none, in all eight rows. Recounted: 64 of 120 by frequency and 21 of 120 by score; 97 and 65 of 1,200. The audit's own run reported 0, 21 and 61 of 120, with the score moving more. Here it is the other way round. A likely reason, not measured: fewest-first reads by exact count, and 48 more records of one group change every count among that group's words, while the score's leading terms keep their lead.
- **The mark, with a new branch counted at any level.** In `plain` under the score, 39 of 60 gained records add nothing with the order held and 38 with it extended: 3 × 39 = 117 is under 2 × 60 = 120, so the mark stays clear. Recounted, 41 add nothing, 3 × 41 = 123, and the mark turns to saturated. Nothing differs between those rows but the recount. Under fewest-first a recount takes the records that add nothing from 27 to 10.
- **The price.** The last column is the largest share of the new group that one branch, 4/5 the group's own, holds. In `mixed` it is 0 of 20 with the order held or extended and 8 or 14 of 20 once recounted. Under the rule a new term is read after every old one, so a record of a new group sits under whichever old terms it holds, the shared words, and the group has no branch of its own until an order is taken at the next window. In `plain` under the score the figure is 8 of 12 even with the order held, by an accident of this corpus: the shared words are last in that order, no earlier record is read first by the shared word those 8 land on, and they are alone there.
- **An extension still lets a mark see new records.** Extended, the gained records begin 58 branches against 52 held in `plain` under fewest-first, and 44 against 35 in `mixed` under the score: the new terms split the records that hold them further, as section 2 says, without moving any earlier record.

## 6. The ticket's worked case

A window gains 60 records and 50 add nothing: 3 × 50 = 150 is at least 2 × 60 = 120, so the category is saturated. If a recount makes 16 of those 50 begin a branch, 34 add nothing: 3 × 34 = 102 is under 120 and above 60, so the count lies between the two thresholds and the mark does not turn. `mark(60, 50)` and `mark(60, 34)` are a test.

In this corpus the turn went the other way, from clear to saturated (section 5). Either way a recount alone changes what the mark says, and holding or extending the order removes that.

## 7. At which level a new branch counts

Design section 8 says a gained record adds something when it "began a new branch of the category's record tree". It does not say at which level. The table counts both readings, and they disagree.

- **Any level.** In `plain`, 21 to 33 of 60 gained records began a branch with the order held, though 48 of the 60 are more of a group already there: a combination of three words that no earlier record had is a new branch. Read this way a category with varied records is slow to saturate.
- **The first level only.** Almost none begin a branch, 0 to 6 of 60 or 120, and every row is saturated. Under the rule of section 1 a new term can head a first-level branch inside the window only for a record that holds no old ranked term at all.

This is for E30-T06 to settle with the owner. Finding 01 counts a branch as a candidate at 8 records; a third reading, a branch that reaches that size inside the window, was not measured.

## 8. A record erased inside the window

What the reference does (`window(..., erased=...)`, with tests):

1. **The order is held.** It is not recounted for the erasure.
2. **The record leaves every branch it was in.** No other record's path changes, since a path depends on a record's own terms and the order.
3. **The counts are those of the records left**, as if the erased record had never been written. Gained and adding-nothing both fall with an erased gained record. A branch whose first record is erased is begun by the next record in it: if that is a gained record it now counts as having begun the branch, and the mark may change.
4. **A branch with no record left is gone**, and one left with fewer than 8 is no longer a candidate.

One point is open, for E30-T06 and the owner. The tree is derived and rebuilt from the log, and after an erasure the log no longer holds the record. If a rebuild worked the order out again as of the window's start, it would count without the erased record, and could give another order: a term held by exactly 8 records falls to 7 and is no longer eligible. The test `test_a_recount_after_erasure_is_another_order_and_can_move_a_record` shows it: the checker refuses that order as `term-dropped`, and 7 records move. So to hold the order through an erasure, the order as taken, a list of term ids and nothing of any record, has to be kept for the length of the window; or a rebuild has to accept the move. The kept list says only that each term was held by at least 8 records when it was taken. This finding does not choose.

## 9. What was not done

- Synthetic records only. No reply's use and no level of a grade is modelled, so "adds something" is by branch alone.
- The floor of 20 gained records is a stand-in. The design leaves the floor and the window's length to calibration (section 12, item 4).
- Two windows, of 60 and 120 gained records, from one generator and one skew.
- How the window's start is named in the log, and how a held order is stored, are E30-T06's.
- No Rust and no vectors.

## 10. Run it again

```sh
python3 -I tools/ref/record_tree.py window
python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v
```
