# Finding 01 · Two bounded candidate orders of terms for the record tree

- **Kind** Measurement on synthetic records. Nothing here is a decision or a shipped rule: [E46-T03](../../epic-46-category-experiments/tickets/E46-T03-branch-study.md) makes the comparison and [E30-T06](../../epic-30-categories/tickets/E30-T06-record-tree.md) builds the order it recommends.
- **Checked** 2026-12-23, by hand on one Mac with Python 3.13.3, on a branch cut from `0c452a0`. A check run by hand supports nothing until CI passes.
- **Bears on** [E56-T01](../tickets/E56-T01-bounded-orders.md) and RULE-56-01; an input to E46-T03 and E30-T06.

The reference is `tools/ref/record_tree.py`, with its tests in `tools/ref/tests/test_record_tree.py`. Every table below is printed by `python3 -I tools/ref/record_tree.py`, and the tests pin the figures of section 6, so a change to the code that moves a figure fails a test.

In short: reading the terms held by the fewest records first gives pure branches and finds no planted group whole, in any corpus here. The co-occurrence score finds 4 of 4 groups in the audit-sized corpus and 5 of 6 in the mixed one, at the same purity, for at most 120 pairs a record. It fails where section 9 says: a group written in two languages, a group with no leading word, sparse records, and a group that holds more than half its category.

## 1. The tree the orders are judged on

Design section 8 has the tree read a record's term ids in a named order. Here a record's path is its ranked terms in that order, at most three of them. Each start of a path is a branch, and a record is in every branch its path passes through. A record with no ranked term has an empty path and stays at the top. A branch counts as a candidate once it holds 8 records, the count step 1 asks of a kind; sessions and days are not modelled.

A record's terms are read as a set, and a branch lists its records by record id. So the order records arrive in, the order of a record's terms and a repeated term change nothing (section 8).

## 2. The limits, and what happens past each

| Limit | Value | Past it |
|---|---|---|
| Least record count for a term to be eligible | 8 | A term held by fewer records is never ranked. Eight is step 1's count for a kind: a term in fewer records cannot head a branch that passes step 1. |
| Most terms an order ranks | 128 | The eligible terms held by the most records are kept, a tie going to the smaller term id. The others are left out: the tree never reads them, and the order reports how many there were. A record that holds only left-out terms stays at the top. |
| Most terms of one record whose pairs are counted | 16 | The record's ranked terms held by the fewest records are taken, a tie going to the smaller term id. Its other terms add no pair, so a record adds at most 16 × 15 / 2 = 120 pairs whatever its length. The tree may still read them. |
| Terms of a record the tree reads | 3 | Later terms are not read. |

The first two limits apply to all three orders, so only the order differs between them. The third applies to the co-occurrence score alone.

One thing has no limit: counting how many records hold each term keeps one whole number for each different term in the category. At 50,000 records the mixed corpus has 335,916 different terms, nearly all of them held by one record. The exact index already keeps a row for each term, so a build inside the app could read the counts from it; this reference counts them itself.

## 3. The three orders

| Name | Order of the kept terms | Ties |
|---|---|---|
| `keyed-lexical/0` | The term ids' own order. Term ids are keyed hashes, so this order means nothing. It is the baseline the design names. | None: ids differ |
| `fewest-records-first/0` | Fewest records first | Smaller term id first |
| `co-occurrence/0` | Highest score first (section 4) | Smaller term id first |

A term's only number is its position in the order, 0 to 127. No term is mapped to a prime, and nothing is multiplied into a code.

## 4. The score

The audit gave the score's bounds and not its formula. This is the formula defined here.

Let N be the number of records in the category. For a kept term a, let t(a) be the number of records that took a, that is, had a among the at most 16 terms taken from them. For two kept terms, let c(a, b) be the number of records that took both.

Chance would give a pair t(a) × t(b) / N records. Terms a and b are **bound** when both of these hold:

1. the pair was met at least twice as often as chance: c(a, b) × N ≥ 2 × t(a) × t(b);
2. its count is above chance by at least three times the square root of what chance would give: (c(a, b) × N − t(a) × t(b))² ≥ 9 × t(a) × t(b) × N, with c(a, b) × N > t(a) × t(b).

**score(a) = the sum of c(a, b) over every term b that a is bound to.**

The order is highest score first, a tie going to the smaller term id.

Both tests compare a fraction with a fraction, and both are done by cross-multiplying: the first is c / (t(a) × t(b) / N) ≥ 2 multiplied through by t(a) × t(b), and the second is (c − t(a) × t(b) / N)² ≥ 9 × t(a) × t(b) / N multiplied through by N². Nothing is divided and no root is taken. The code keeps every score as a pair of whole numbers, a numerator and a denominator, and compares two scores by cross-multiplying. This formula's denominator is 1, so for it that comparison is of two whole numbers; the `per-record` formula of section 7 has unequal denominators and is compared the same way.

Why each part:

- **The sum, not a share.** A term's score is how many records support its ties, so a term that leads a group outranks a term found in a part of it, and the tree reads the wider term first. Dividing by the term's own record count loses this: see `per-record` in section 7, which finds no group in five of seven corpora.
- **Twice chance.** A word every group shares is met with everything about as often as chance gives, and scores nothing. The test is a ratio, so it means the same at 120 records and at 50,000.
- **Three times the root.** Two terms held by 5 records each among 50, met together twice, pass the first test on a count of 2 against a chance of 1/2. The second test asks for enough records that this is not luck.

The largest product is the square in the second test, at most N⁴. At 50,000 records that is under 2⁶³; past about 55,000 records it is not, so a Rust build should hold these products in 128 bits.

## 5. The corpus

The audit's corpus did not arrive, so the generator here is new. `corpus(seed, sizes, ...)` plants groups, and every record belongs to one. The words are made-up syllables, and a term id is the first 16 bytes of HMAC-SHA256 of the word under a key made from the seed, the same construction as the exact index's term ids. No order sees a word or a planted group: groups are used only to measure. The generator's draws are xorshift64*, as the scenario format uses, so a seed gives the same corpus on any machine.

- **A plain record** holds 3 to 6 of its group's 12 words, 2 to 4 of 10 words every group shares, and 0 to 2 noise words from a pool with one word for each record. A group's words are drawn by the whole weights 12, 6, 4, 3, 2, 2, 1, 1, 1, 1, 1, 1, so a few words lead, as in real text.
- **A sparse record** holds 1 to 3 terms.
- **A long record** holds its group's whole vocabulary, three words from each of two other groups, every shared word, 200 to 300 words no other record holds, and some repeats.
- **A group in two languages** is written in two made-up scripts, a record in one or the other and one in eight, by the draw, in both (37 of 240 in `multilingual`). Its two vocabularies, and the shared words of each script, have no term id in common.

| Corpus | Seed | Records | Groups | What it is for |
|---|---|---|---|---|
| `plain` | 5601 | 120 | 4 of 30 | The audit's size |
| `mixed` | 5602 | 1,200 | 300, 300, 240, 180, 120, 60 | The third group in two languages; 1 record in 10 sparse, 1 in 40 long |
| `multilingual` | 5603 | 240 | 4 of 60 | Every group in two languages |
| `sparse` | 5604 | 240 | 4 of 60 | Every record sparse |
| `long` | 5605 | 240 | 4 of 60 | 50 of the 240 records long |
| `flat` | 5606 | 240 | 4 of 60 | Every word of a group equally likely: no word leads |
| `recurring-noise` | 5607 | 240 | 4 of 60 | A noise pool of 24 words, so noise words pass the least record count |
| `many-groups` | 5608 | 960 | 24 of 40 | 212 eligible terms: past the limit of 128 |
| `one-large` | 5609 | 240 | 150, 30, 30, 30 | One group holds more than half the category |

The cost run of section 8 uses the mixed shape at 500, 5,000 and 50,000 records, with seeds 5612, 5613 and 5614.

## 6. Purity with coverage, missed groups, memory and pair count

Each figure is a whole count.

- **Covered at level 1**: records in a first-level branch of at least 8 records.
- **Purity at level 1**: of those records, how many are of their branch's largest planted group.
- **Groups found**: a group is found when one branch of at least 8 records, at any level, has at least 4/5 of its records in the group and holds at least 2/3 of the group. It is missed otherwise.
- **Pairs**: pairs added while working out the order.
- **Memory**: whole numbers held, as counts of different terms + the pair table + branches of the tree.

| Corpus | Order | Records | Ranked | Left out | Covered at level 1 | Purity at level 1 | Groups found | Pairs | Memory: counts + pair table + branches |
|---|---|---|---|---|---|---|---|---|---|
| plain | keyed-lexical/0 | 120 | 39 | 0 | 109 of 120 (90%) | 79 of 109 (72%) | 2 of 4 | 0 | 129 + 0 + 137 |
| plain | fewest-records-first/0 | 120 | 39 | 0 | 50 of 120 (41%) | 50 of 50 (100%) | 0 of 4 | 0 | 129 + 0 + 214 |
| plain | co-occurrence/0 | 120 | 39 | 0 | 111 of 120 (92%) | 111 of 111 (100%) | 4 of 4 | 2379 | 129 + 1521 + 80 |
| mixed | keyed-lexical/0 | 1200 | 104 | 0 | 1126 of 1200 (93%) | 600 of 1126 (53%) | 0 of 6 | 0 | 8911 + 0 + 671 |
| mixed | fewest-records-first/0 | 1200 | 104 | 0 | 1006 of 1200 (83%) | 990 of 1006 (98%) | 0 of 6 | 0 | 8911 + 0 + 1405 |
| mixed | co-occurrence/0 | 1200 | 104 | 0 | 1126 of 1200 (93%) | 1102 of 1126 (97%) | 5 of 6 | 32077 | 8911 + 10816 + 500 |
| multilingual | keyed-lexical/0 | 240 | 86 | 0 | 203 of 240 (84%) | 181 of 203 (89%) | 0 of 4 | 0 | 274 + 0 + 314 |
| multilingual | fewest-records-first/0 | 240 | 86 | 0 | 99 of 240 (41%) | 99 of 99 (100%) | 0 of 4 | 0 | 274 + 0 + 432 |
| multilingual | co-occurrence/0 | 240 | 86 | 0 | 210 of 240 (87%) | 210 of 210 (100%) | 0 of 4 | 7940 | 274 + 7396 + 168 |
| sparse | keyed-lexical/0 | 240 | 17 | 0 | 182 of 240 (75%) | 102 of 182 (56%) | 0 of 4 | 0 | 48 + 0 + 99 |
| sparse | fewest-records-first/0 | 240 | 17 | 0 | 215 of 240 (89%) | 132 of 215 (61%) | 0 of 4 | 0 | 48 + 0 + 99 |
| sparse | co-occurrence/0 | 240 | 17 | 0 | 182 of 240 (75%) | 102 of 182 (56%) | 0 of 4 | 200 | 48 + 289 + 99 |
| long | keyed-lexical/0 | 240 | 58 | 0 | 215 of 240 (89%) | 156 of 215 (72%) | 0 of 4 | 0 | 12910 + 0 + 233 |
| long | fewest-records-first/0 | 240 | 58 | 0 | 106 of 240 (44%) | 101 of 106 (95%) | 0 of 4 | 0 | 12910 + 0 + 351 |
| long | co-occurrence/0 | 240 | 58 | 0 | 201 of 240 (83%) | 177 of 201 (88%) | 2 of 4 | 10695 | 12910 + 3364 + 229 |
| flat | keyed-lexical/0 | 240 | 58 | 0 | 184 of 240 (76%) | 101 of 184 (54%) | 0 of 4 | 0 | 202 + 0 + 320 |
| flat | fewest-records-first/0 | 240 | 58 | 0 | 171 of 240 (71%) | 171 of 171 (100%) | 0 of 4 | 0 | 202 + 0 + 338 |
| flat | co-occurrence/0 | 240 | 58 | 0 | 183 of 240 (76%) | 183 of 183 (100%) | 0 of 4 | 6206 | 202 + 3364 + 278 |
| recurring-noise | keyed-lexical/0 | 240 | 73 | 0 | 198 of 240 (82%) | 171 of 198 (86%) | 0 of 4 | 0 | 82 + 0 + 354 |
| recurring-noise | fewest-records-first/0 | 240 | 73 | 0 | 88 of 240 (36%) | 63 of 88 (71%) | 0 of 4 | 0 | 82 + 0 + 485 |
| recurring-noise | co-occurrence/0 | 240 | 73 | 0 | 215 of 240 (89%) | 215 of 215 (100%) | 4 of 4 | 7664 | 82 + 5329 + 124 |
| many-groups | keyed-lexical/0 | 960 | 128 | 84 | 900 of 960 (93%) | 762 of 900 (84%) | 9 of 24 | 0 | 920 + 0 + 946 |
| many-groups | fewest-records-first/0 | 960 | 128 | 84 | 783 of 960 (81%) | 783 of 783 (100%) | 0 of 24 | 0 | 920 + 0 + 810 |
| many-groups | co-occurrence/0 | 960 | 128 | 84 | 855 of 960 (89%) | 855 of 855 (100%) | 24 of 24 | 15297 | 920 + 16384 + 623 |
| one-large | keyed-lexical/0 | 240 | 46 | 0 | 208 of 240 (86%) | 168 of 208 (80%) | 0 of 4 | 0 | 214 + 0 + 236 |
| one-large | fewest-records-first/0 | 240 | 46 | 0 | 147 of 240 (61%) | 147 of 147 (100%) | 0 of 4 | 0 | 214 + 0 + 368 |
| one-large | co-occurrence/0 | 240 | 46 | 0 | 223 of 240 (92%) | 223 of 223 (100%) | 3 of 4 | 5796 | 214 + 2116 + 213 |

The largest share of each group that any one branch holds, among branches 4/5 the group's own, shows how far a missed group was from found:

| Corpus | Order | Largest share of each planted group that one branch, 4/5 its own, holds |
|---|---|---|
| plain | keyed-lexical/0 | 8 of 30, 20 of 30, 23 of 30, 0 of 30 |
| plain | fewest-records-first/0 | 9 of 30, 8 of 30, 9 of 30, 8 of 30 |
| plain | co-occurrence/0 | 27 of 30, 29 of 30, 28 of 30, 27 of 30 |
| mixed | keyed-lexical/0 | 88 of 300, 59 of 300, 63 of 240, 23 of 180, 16 of 120, 20 of 60 |
| mixed | fewest-records-first/0 | 44 of 300, 44 of 300, 20 of 240, 25 of 180, 19 of 120, 10 of 60 |
| mixed | co-occurrence/0 | 237 of 300, 248 of 300, 117 of 240, 147 of 180, 97 of 120, 49 of 60 |
| multilingual | keyed-lexical/0 | 13 of 60, 19 of 60, 21 of 60, 20 of 60 |
| multilingual | fewest-records-first/0 | 8 of 60, 9 of 60, 9 of 60, 9 of 60 |
| multilingual | co-occurrence/0 | 35 of 60, 29 of 60, 35 of 60, 39 of 60 |
| sparse | keyed-lexical/0 | 11 of 60, 13 of 60, 15 of 60, 11 of 60 |
| sparse | fewest-records-first/0 | 14 of 60, 12 of 60, 12 of 60, 14 of 60 |
| sparse | co-occurrence/0 | 11 of 60, 13 of 60, 15 of 60, 11 of 60 |
| long | keyed-lexical/0 | 35 of 60, 20 of 60, 18 of 60, 10 of 60 |
| long | fewest-records-first/0 | 17 of 60, 17 of 60, 16 of 60, 18 of 60 |
| long | co-occurrence/0 | 33 of 60, 44 of 60, 46 of 60, 36 of 60 |
| flat | keyed-lexical/0 | 13 of 60, 14 of 60, 22 of 60, 18 of 60 |
| flat | fewest-records-first/0 | 18 of 60, 16 of 60, 16 of 60, 16 of 60 |
| flat | co-occurrence/0 | 30 of 60, 29 of 60, 29 of 60, 29 of 60 |
| recurring-noise | keyed-lexical/0 | 8 of 60, 18 of 60, 30 of 60, 33 of 60 |
| recurring-noise | fewest-records-first/0 | 8 of 60, 9 of 60, 0 of 60, 9 of 60 |
| recurring-noise | co-occurrence/0 | 57 of 60, 52 of 60, 53 of 60, 53 of 60 |
| many-groups | keyed-lexical/0 | from 0 to 39 of 40 |
| many-groups | fewest-records-first/0 | from 14 to 24 of 40 |
| many-groups | co-occurrence/0 | from 31 to 39 of 40 |
| one-large | keyed-lexical/0 | 33 of 150, 0 of 30, 8 of 30, 13 of 30 |
| one-large | fewest-records-first/0 | 26 of 150, 8 of 30, 8 of 30, 8 of 30 |
| one-large | co-occurrence/0 | 50 of 150, 28 of 30, 30 of 30, 24 of 30 |

And by level, for the two main corpora:

| Corpus | Order | Level | Branches | Records | Largest group | Best share of each group |
|---|---|---|---|---|---|---|
| plain | keyed-lexical/0 | 1 | 5 | 109 | 79 | 8 of 30, 20 of 30, 23 of 30, 0 of 30 |
| plain | keyed-lexical/0 | 2 | 3 | 40 | 35 |  |
| plain | keyed-lexical/0 | 3 | 0 | 0 | 0 |  |
| plain | fewest-records-first/0 | 1 | 6 | 50 | 50 | 9 of 30, 8 of 30, 9 of 30, 8 of 30 |
| plain | fewest-records-first/0 | 2 | 0 | 0 | 0 |  |
| plain | fewest-records-first/0 | 3 | 0 | 0 | 0 |  |
| plain | co-occurrence/0 | 1 | 4 | 111 | 111 | 27 of 30, 29 of 30, 28 of 30, 27 of 30 |
| plain | co-occurrence/0 | 2 | 4 | 81 | 81 |  |
| plain | co-occurrence/0 | 3 | 4 | 49 | 49 |  |
| mixed | keyed-lexical/0 | 1 | 19 | 1126 | 600 | 88 of 300, 59 of 300, 63 of 240, 23 of 180, 16 of 120, 20 of 60 |
| mixed | keyed-lexical/0 | 2 | 33 | 814 | 671 |  |
| mixed | keyed-lexical/0 | 3 | 30 | 444 | 430 |  |
| mixed | fewest-records-first/0 | 1 | 51 | 1006 | 990 | 44 of 300, 44 of 300, 20 of 240, 25 of 180, 19 of 120, 10 of 60 |
| mixed | fewest-records-first/0 | 2 | 14 | 135 | 135 |  |
| mixed | fewest-records-first/0 | 3 | 1 | 8 | 8 |  |
| mixed | co-occurrence/0 | 1 | 16 | 1126 | 1102 | 237 of 300, 248 of 300, 117 of 240, 147 of 180, 97 of 120, 49 of 60 |
| mixed | co-occurrence/0 | 2 | 25 | 948 | 945 |  |
| mixed | co-occurrence/0 | 3 | 29 | 671 | 669 |  |

What this shows:

- **Fewest records first is pure and finds nothing.** Its first-level purity is 100% in five corpora and at least 95% in two more, and it finds 0 groups in all nine. It reads a record's rarest eligible term first, so each group is cut into as many branches as it has rare words: the largest share of a group in one branch is 9 of 30 in `plain` and 44 of 300 in `mixed`. In `plain` only 50 of 120 records sit in a branch of at least 8. This is the case RULE-46-03 warns of: a pure order that loses the useful branches.
- **The co-occurrence order finds the groups at the same purity.** 4 of 4 in `plain` with 111 of 111 pure, 5 of 6 in `mixed` with 1,102 of 1,126, 24 of 24 in `many-groups`. The group it misses in `mixed` is the one in two languages.
- **Noise that passes the least record count breaks fewest-first.** In `recurring-noise` its coverage falls to 88 of 240 and purity to 63 of 88, because a noise word held by 8 records is read before every word of a group. The score leaves the same words at the end of its order, and finds 4 of 4.
- **The baseline is neither pure nor whole**, as expected of an order that means nothing: 600 of 1,126 in `mixed`. Its 2 of 4 in `plain` is luck: a leading word's id happened to sort early.
- **The audit reported purity 1 for the bounded order on its 120 records.** On `plain`, the same size, both candidates are at 100% here. Purity alone does not tell them apart; groups found does.

## 7. How the result depends on the formula and its settings

Each cell is groups found, then purity at level 1. The first row is the score as defined. A row changes one thing.

| Formula | Times | Spread | Terms of a record | Most terms | Least records | plain | mixed | many-groups | one-large | multilingual | long | mixed at 5,000 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bound | 2/1 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1102 of 1126 | 24 of 24; 855 of 855 | 3 of 4; 223 of 223 | 0 of 4; 210 of 210 | 2 of 4; 177 of 201 | 5 of 6; 4760 of 4848 |
| bound | 3/2 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1107 of 1126 | 24 of 24; 855 of 855 | 4 of 4; 231 of 231 | 0 of 4; 94 of 203 | 2 of 4; 177 of 201 | 5 of 6; 4765 of 4844 |
| bound | 3/1 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1102 of 1126 | 24 of 24; 855 of 855 | 3 of 4; 226 of 226 | 0 of 4; 214 of 214 | 1 of 4; 194 of 211 | 5 of 6; 4762 of 4852 |
| bound | 2/1 | 2 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1101 of 1123 | 24 of 24; 857 of 857 | 3 of 4; 208 of 208 | 0 of 4; 215 of 221 | 2 of 4; 181 of 200 | 5 of 6; 4760 of 4848 |
| bound | 2/1 | 4 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1102 of 1126 | 24 of 24; 855 of 855 | 3 of 4; 221 of 221 | 0 of 4; 213 of 213 | 2 of 4; 177 of 201 | 5 of 6; 4760 of 4848 |
| times-only | 2/1 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1097 of 1114 | 23 of 24; 848 of 865 | 3 of 4; 211 of 211 | 0 of 4; 215 of 215 | 2 of 4; 181 of 200 | 5 of 6; 4760 of 4848 |
| times-only | 3/2 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1100 of 1106 | 0 of 24; 259 of 885 | 4 of 4; 231 of 231 | 0 of 4; 72 of 219 | 0 of 4; 161 of 207 | 5 of 6; 4767 of 4841 |
| spread-only | 2/1 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1107 of 1126 | 24 of 24; 855 of 855 | 4 of 4; 231 of 231 | 0 of 4; 94 of 203 | 2 of 4; 177 of 201 | 0 of 6; 2165 of 4884 |
| above-chance | 2/1 | 3 | 16 | 128 | 8 | 4 of 4; 111 of 111 | 3 of 6; 1033 of 1151 | 0 of 24; 63 of 952 | 4 of 4; 231 of 231 | 0 of 4; 75 of 219 | 0 of 4; 158 of 204 | 4 of 6; 4647 of 4877 |
| per-record | 2/1 | 3 | 16 | 128 | 8 | 3 of 4; 92 of 92 | 0 of 6; 1045 of 1061 | 1 of 24; 770 of 770 | 0 of 4; 176 of 176 | 0 of 4; 160 of 160 | 0 of 4; 108 of 116 | 0 of 6; 4837 of 4937 |
| all-pairs | 2/1 | 3 | 16 | 128 | 8 | 0 of 4; 33 of 114 | 0 of 6; 409 of 1157 | 0 of 24; 57 of 955 | 1 of 4; 152 of 230 | 0 of 4; 78 of 227 | 0 of 4; 66 of 223 | 0 of 6; 1693 of 4895 |
| bound | 2/1 | 3 | 4 | 128 | 8 | 4 of 4; 93 of 93 | 0 of 6; 1093 of 1114 | 24 of 24; 846 of 846 | 2 of 4; 225 of 225 | 0 of 4; 175 of 175 | 3 of 4; 170 of 196 | 0 of 6; 4756 of 4867 |
| bound | 2/1 | 3 | 8 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1099 of 1123 | 24 of 24; 855 of 855 | 3 of 4; 223 of 223 | 0 of 4; 170 of 214 | 3 of 4; 189 of 220 | 5 of 6; 4756 of 4863 |
| bound | 2/1 | 3 | 32 | 128 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1090 of 1102 | 24 of 24; 855 of 855 | 3 of 4; 223 of 223 | 0 of 4; 210 of 210 | 0 of 4; 132 of 232 | 5 of 6; 4748 of 4860 |
| bound | 2/1 | 3 | 16 | 32 | 8 | 4 of 4; 111 of 111 | 3 of 6; 1044 of 1143 | 9 of 24; 471 of 943 | 3 of 4; 219 of 219 | 0 of 4; 159 of 213 | 0 of 4; 152 of 232 | 3 of 6; 4669 of 4917 |
| bound | 2/1 | 3 | 16 | 64 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1104 of 1126 | 22 of 24; 840 of 892 | 3 of 4; 223 of 223 | 0 of 4; 184 of 205 | 2 of 4; 177 of 201 | 5 of 6; 4769 of 4886 |
| bound | 2/1 | 3 | 16 | 256 | 8 | 4 of 4; 111 of 111 | 5 of 6; 1102 of 1126 | 24 of 24; 855 of 855 | 3 of 4; 223 of 223 | 0 of 4; 210 of 210 | 2 of 4; 177 of 201 | 5 of 6; 4760 of 4848 |
| bound | 2/1 | 3 | 16 | 128 | 4 | 4 of 4; 111 of 111 | 5 of 6; 1102 of 1126 | 24 of 24; 855 of 855 | 3 of 4; 223 of 223 | 0 of 4; 219 of 219 | 2 of 4; 177 of 201 | 5 of 6; 4760 of 4850 |
| bound | 2/1 | 3 | 16 | 128 | 16 | 4 of 4; 111 of 111 | 5 of 6; 1102 of 1124 | 24 of 24; 855 of 855 | 3 of 4; 218 of 218 | 0 of 4; 163 of 211 | 2 of 4; 177 of 201 | 5 of 6; 4760 of 4848 |

- **Both tests are needed.** With the first test alone at twice chance the result is close (23 of 24 in `many-groups`), but at 3/2 it finds 0 of 24 there: among groups of 40 records, shared words pass by luck. With the second test alone the result is as good up to 1,200 records and collapses at 5,000, to 0 of 6 at a purity of 2,165 of 4,884: with enough records a tie a little above chance passes, and the most shared word is read first. Each test covers the other's failure.
- **The factor of two is a trade.** At 3/2 the group that holds more than half of `one-large` is found, 4 of 4, and the words one language shares become bound to each other, so `multilingual` splits by language first, 94 of 203 pure. At 3 the result is the same or worse. Any factor f misses a group that holds more than 1/f of its category.
- **The number 3 in the second test matters little here**: 2 and 4 give the same groups found.
- **Other formulas.** Summing every pair, with no test, reads the most shared words first: 0 groups in six of seven corpora. Summing the count above chance, with no threshold, works at 120 records and fails in `many-groups`. Dividing by the term's record count, the one formula with unequal denominators, is pure and finds almost nothing, like fewest-first.
- **16 terms of a record.** 8 gives nearly the same result and 4 loses `mixed`. 32 is no better and is worse in `long`, 0 of 4.
- **128 terms.** 64 loses 2 of 24 groups in `many-groups` and 32 loses 15. 256, which ranks all 212 eligible terms there, changes nothing in these corpora.
- **The least record count.** 4 and 16 find the same groups as 8. At 16 `multilingual` loses purity, 163 of 211.

## 8. Cost from 500 to 50,000 records

Steps are counted, not timed: each term read while counting, each different term looked at when the kept terms are chosen, each pair added, and each pair of kept terms scored. The milliseconds and peak bytes are one run on one Mac under Python 3.13.3 and are not a result.

| Records | Order | Terms read | Different terms | Pairs | Pairs scored | All steps | Steps a record | Most pairs allowed | Milliseconds | Peak bytes |
|---|---|---|---|---|---|---|---|---|---|---|
| 500 | keyed-lexical/0 | 8785 | 4700 | 0 | 0 | 13485 | 26.97 | 60000 | 1 | 188928 |
| 500 | fewest-records-first/0 | 8785 | 4700 | 0 | 0 | 13485 | 26.97 | 60000 | 1 | 188928 |
| 500 | co-occurrence/0 | 8785 | 4700 | 13613 | 9506 | 36604 | 73.20 | 60000 | 7 | 195208 |
| 5000 | keyed-lexical/0 | 74064 | 33163 | 0 | 0 | 107227 | 21.44 | 600000 | 15 | 1378144 |
| 5000 | fewest-records-first/0 | 74064 | 33163 | 0 | 0 | 107227 | 21.44 | 600000 | 14 | 1378144 |
| 5000 | co-occurrence/0 | 74064 | 33163 | 133846 | 10712 | 251785 | 50.35 | 600000 | 46 | 1378304 |
| 50000 | keyed-lexical/0 | 748171 | 335916 | 0 | 0 | 1084087 | 21.68 | 6000000 | 242 | 11570944 |
| 50000 | fewest-records-first/0 | 748171 | 335916 | 0 | 0 | 1084087 | 21.68 | 6000000 | 200 | 11570944 |
| 50000 | co-occurrence/0 | 748171 | 335916 | 1348914 | 10712 | 2443713 | 48.87 | 6000000 | 589 | 11571104 |

For any corpus the steps are at most 2 × the terms read + 120 × the records + 128 × 127, which the tests check at each size. So for records of bounded length the cost is linear in the record count. Here ten times the records cost under ten times the steps for the score, 36,604 then 251,785 then 2,443,713, and 7.95 then 10.11 times for fewest-first, whose steps follow the terms read: the three corpora differ a little in how many long records they drew.

- The pairs stay far below their limit: 1,348,914 of 6,000,000 allowed at 50,000 records, 27 a record.
- The pair table is 128 × 128 whole numbers at most and does not grow with the records.
- A record's own cost is its length, since each of its terms is read once. A long record costs more to read and no more than 120 pairs.
- Fewest-first costs under half the steps of the score and keeps no pair table.

## 9. Twenty shuffles

Each order was worked out again over 20 shuffles of the records and of each record's terms, with seeds 1 to 20.

| Corpus | Order | Shuffles | Same order of terms | Same tree |
|---|---|---|---|---|
| mixed | keyed-lexical/0 | 20 | 20 | 20 |
| mixed | fewest-records-first/0 | 20 | 20 | 20 |
| mixed | co-occurrence/0 | 20 | 20 | 20 |
| long | keyed-lexical/0 | 20 | 20 | 20 |
| long | fewest-records-first/0 | 20 | 20 | 20 |
| long | co-occurrence/0 | 20 | 20 | 20 |
| many-groups | keyed-lexical/0 | 20 | 20 | 20 |
| many-groups | fewest-records-first/0 | 20 | 20 | 20 |
| many-groups | co-occurrence/0 | 20 | 20 | 20 |

The tests check the same, and that the scores and step counts are equal too.

## 10. Where each order fails

| Order | Failure case | Corpus and figure |
|---|---|---|
| Fewest records first | Finds no group whole: a group is cut by its rare words | Every corpus: 0 groups found |
| Fewest records first | Noise at the least record count is read first | `recurring-noise`: 88 of 240 covered, 63 of 88 pure |
| Fewest records first | Small branches: few reach 8 records | `plain`: 50 of 120 covered |
| Co-occurrence | A group written in two languages is two groups to it | `multilingual`: 0 of 4, each group split about in half; `mixed`: the third group, 117 of 240 |
| Co-occurrence | A group with no leading word is cut by whichever of its words scores highest | `flat`: 0 of 4, 29 or 30 of 60 in the best branch |
| Co-occurrence | A group that holds more than half its category cannot pass twice chance | `one-large`: the group of 150 is missed, 50 of 150 in its best branch |
| Co-occurrence | Long records that quote other groups tie those groups together | `long`: 2 of 4, 177 of 201 pure |
| Co-occurrence | Past 128 terms, groups whose words are left out are lost | `many-groups` at a limit of 32: 9 of 24 |
| Both | Records of 1 to 3 terms give the tree too little to read | `sparse`: 0 of 4; 132 of 215 and 102 of 182 pure |

## 11. Which order this ticket would hand to E46-T03

Both, with the co-occurrence order as the one to beat. This is a recommendation for E46-T03's comparison, not a choice of order: design section 8 and the decision of 2026-12-23 leave that to E46-T03 and the owner.

- The co-occurrence order is the only one of the three that finds planted groups, and it does so at the purity of fewest-first and within the audit's bounds. Its cost is linear and its pair table is fixed.
- Fewest-first is worth carrying as the cheap comparison: no pair table, under half the steps, and its purity is real. It does not win on purity alone, since it finds no group and covers fewer records in branches large enough to propose.
- What E46-T03 should press on: the factor of two against a category with one dominant group; groups in two languages, where no order over term ids can help and a person's merge or an alias is the design's answer; and whether real categories have leading words as these planted groups do. The planted groups were written by the same hand as the score, so E46-T03's own corpora are the independent test.

## 12. What was not done

- Synthetic records only, from one generator. No real chat was read.
- Idle time in the app was not measured; E46-T03 asks for it.
- Step 1's sessions and days are not modelled: a branch is a candidate here at 8 records.
- No Rust, no vectors and no rule version: the names ending in `/0` are labels for this comparison.
- The score's formula is this ticket's, not the audit's, whose formula did not arrive.

## 13. Run it again

```sh
python3 -I tools/ref/record_tree.py
python3 -I tools/ref/record_tree.py orders best levels formulas cost shuffles
python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v
```
