# Finding 03 · Saturation counts at each level of a place

- **Kind** Reference code with a vector and two synthetic runs. Nothing here is a decision or a shipped rule: [E30-T06](../../epic-30-categories/tickets/E30-T06-record-tree.md) builds saturation marks.
- **Checked** 2026-12-23, by hand on one Mac with Python 3.13.3, on a branch cut from `0c452a0`. A check run by hand supports nothing until CI passes.
- **Bears on** [E56-T03](../tickets/E56-T03-level-counts.md) and RULE-56-03; an input to E30-T06.

The third audit (section 4.3) proposes keeping the two counts behind a saturation mark, records gained and records that added nothing, at a record's place and at each place above it, so that a category at 6 in 10 can be seen to hold one kind at 9 in 10 among others at 3 in 10. Design section 8 already gives every category a mark of its own, and a kind is a category. So the question this finding answers is what the level counts show that those marks do not.

In short: for finding a saturated kind, nothing. The kind's own mark says it. Level counts add three smaller things: the counts of the records placed at a category itself, in no kind, found by subtraction; each kind's exact share of its parent's counts, in one read; and a check that the counts add back. They also bring into the open a point the design does not settle: whether a category's counts include its kinds' records.

The code is `tools/ref/saturation.py` and its tests are `tools/ref/tests/test_saturation.py`.

## 1. What is counted

A place is a path of one to three slots: a category, a kind in it, and a kind in that. Design section 8 caps depth at three. For each record a window gains, `LevelCounts.add(place, nothing)` adds 1 to the gained count, and 1 to the adding-nothing count when the record added nothing, at the record's place and at each place above it. That is one, two or three additions a record, never more: a deeper place is refused. The module is told whether a record added nothing and only counts.

Two pairs of whole numbers are kept for each place:

- `at(place)`: gained and adding nothing at the place with everything under it;
- `here(place)`: the same for the records placed exactly there, in none of its kinds.

`shares(place)` gives one row for each kind one level down, and one for the records placed exactly at the place. Each row has its two counts and each count's share of the place's own, as exact fractions. The shares of each count add up to 1, and the whole counts add back to the place's: `adds_back(place)` checks both, and a test checks it at every place of the runs and of 3,000 drawn records (seed 5633).

`mark(gained, nothing)` is the rule of design section 8 in whole numbers: saturated when 3 × nothing ≥ 2 × gained, clear when 3 × nothing ≤ gained, as it was in between or under the floor. A test checks that it agrees with the same rule in `record_tree.py` on every count up to 44. The floor here is 20 gained records, a stand-in: the design leaves the floor to calibration (section 12, item 4).

## 2. The ticket's vector

Three kinds with 1 of 5, 2 of 5 and 9 of 10 adding nothing give their parent 12 of 20.

| Part | Gained | Added nothing | Share of the parent's gained | Share of the parent's adding nothing |
|---|---|---|---|---|
| first kind | 5 | 1 | 1/4 | 1/12 |
| second kind | 5 | 2 | 1/4 | 1/6 |
| third kind | 10 | 9 | 1/2 | 3/4 |
| placed at the parent | 0 | 0 | 0 | 0 |
| the parent | 20 | 12 | | |

1/12 + 1/6 + 3/4 = 1. The parent's 12 of 20 is 3 in 5: 3 × 12 = 36 is under 2 × 20 = 40 and over 20, so the parent's mark does not turn. The third kind holds half the records and three quarters of those that add nothing.

## 3. The runs

Two runs, each with a fixed seed. A count written "near 3 in 10" is drawn record by record at 3 in 10; the others are exact. The mark starts clear everywhere. A row named `(here)` is the records placed at that place itself; its mark is the rule applied to those counts, which is not a mark the design has.

`one-kind` (seed 5631): one kind at 9 in 10, three siblings and the category's own records near 3 in 10. The kind's 200 records sit in two kinds of its own and at the kind itself.

`no-kind` (seed 5632): every kind near 3 in 10, and the 200 records that fit no kind at 9 in 10.

### one-kind

| Place | Gained | Added nothing | In lowest terms | Share of the gained above | Share of the adding nothing above | Mark, from clear |
|---|---|---|---|---|---|---|
| c | 900 | 417 | 139/300 | - | - | clear |
| c/k1 | 200 | 180 | 9/10 | 2/9 | 60/139 | saturated |
| c/k1/k1a | 120 | 117 | 39/40 | 3/5 | 13/20 | saturated |
| c/k1/k1b | 60 | 48 | 4/5 | 3/10 | 4/15 | saturated |
| c/k1/(here) | 20 | 15 | 3/4 | 1/10 | 1/12 | saturated |
| c/k2 | 200 | 67 | 67/200 | 2/9 | 67/417 | clear |
| c/k3 | 200 | 67 | 67/200 | 2/9 | 67/417 | clear |
| c/k4 | 200 | 74 | 37/100 | 2/9 | 74/417 | clear |
| c/(here) | 100 | 29 | 29/100 | 1/9 | 29/417 | clear |

900 records, 1880 additions, at most 3 a record.

### no-kind

| Place | Gained | Added nothing | In lowest terms | Share of the gained above | Share of the adding nothing above | Mark, from clear |
|---|---|---|---|---|---|---|
| c | 1000 | 426 | 213/500 | - | - | clear |
| c/k1 | 200 | 71 | 71/200 | 1/5 | 1/6 | clear |
| c/k1/k1a | 120 | 45 | 3/8 | 3/5 | 45/71 | clear |
| c/k1/k1b | 60 | 18 | 3/10 | 3/10 | 18/71 | clear |
| c/k1/(here) | 20 | 8 | 2/5 | 1/10 | 8/71 | clear |
| c/k2 | 200 | 56 | 7/25 | 1/5 | 28/213 | clear |
| c/k3 | 200 | 59 | 59/200 | 1/5 | 59/426 | clear |
| c/k4 | 200 | 60 | 3/10 | 1/5 | 10/71 | clear |
| c/(here) | 200 | 180 | 9/10 | 1/5 | 30/71 | saturated |

1000 records, 1980 additions, at most 3 a record.

## 4. What this shows that each category's own mark does not

**For a saturated kind, nothing.** In `one-kind` the kind `c/k1` has 180 of 200 adding nothing and its own mark is saturated. Design section 8 gives it that mark without any count at the level above. The category's 417 of 900 lies between the thresholds, so its mark does not turn, and that is no loss: the idle pass acts on the kind's mark.

What the level counts do add:

1. **The records that fit no kind.** In `no-kind` every mark is clear: each kind is near 3 in 10, and the category is at 426 of 1,000, between the thresholds. Yet the 200 records placed at the category itself are at 180 of 200. Counted with its kinds, the category's mark hides them; taking the kinds' counts from the category's shows them. These are the records a new kind would be raised from, since the record tree's branches are candidate kinds. This is the one case here where the level counts show what no mark shows, and it holds only if a category's own counts include its kinds' records (point 4).
2. **A quicker way to find the kind.** One read of a place gives each kind's share: `c/k1` holds 2/9 of the category's gained records and 60/139 of those that add nothing. Each kind's own mark gives the same answer by visiting each kind. This is convenience and no new fact.
3. **A check.** The parts add back to the whole, exactly. A count that fails to is a fault in the counting.
4. **A point the design leaves open.** Section 8 speaks of "the records it gains" for a category and does not say whether a record placed in a kind is also gained by the category above. The two readings give two marks. Counted with its kinds, a category's mark is a blend, as in section 2: one kind can turn it, or hide in it. Counted alone, the category's mark is the `(here)` row, already about the records that fit no kind, and then point 1 adds nothing either. Level counts hold both readings, `at` and `here`, at three additions a record. Which one a mark is judged on is for E30-T06 and the owner.

What they do not show:

- **Where inside a place the records sit.** For records placed where no kind is open, the level counts give one pair of numbers for the lot. Which branch of the record tree holds the ones that add nothing is another question; the same two counts kept by a record's path in the tree would answer it. That was not built or measured here.
- **A kind under the floor.** A kind that gained 10 records gets no mark, and its row would still show 9 of 10. The floor is there so that no one judges on that few; the row should not be read as a mark.
- **Why.** The counts say where the records that add nothing are and not what they are.

So, plainly: if each category's mark is judged on its own records alone, level counts add little beyond a table and a check. If it is judged with its kinds' records, they add the one thing the marks then hide, the records that fit no kind.

## 5. The cost

Three additions a record at most, and two pairs of whole numbers for each place that holds a record: 1,880 additions for the 900 records of `one-kind` and 1,980 for the 1,000 of `no-kind`. The counts do not depend on the order of the records.

## 6. What was not done

- The audit's further measures of spread by level were left out. The ticket makes them optional, to be included only if a step of the run uses one, and none does.
- Synthetic counts only: whether a record adds nothing is given to the module, not worked out from replies, levels of a grade and branches.
- Dormant and closed kinds, a record that moves between places inside a window, and a record erased inside one were not modelled. An erased record would take its 1 back from each level it was counted at.
- No Rust and no vectors.

## 7. Run it again

```sh
python3 -I tools/ref/saturation.py
python3 -I -m unittest discover -s tools/ref/tests -p 'test_saturation.py' -v
```
