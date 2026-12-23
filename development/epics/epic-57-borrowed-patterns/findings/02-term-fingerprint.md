# Finding 02 · A fingerprint of term ids beside the test model

- **Kind** Measurement, by a spike that is wired into nothing ([spikes/term-fingerprint](../../../../spikes/term-fingerprint/README.md)).
- **Checked** 2026-12-23 and 24, on the branch of E57-T02, cut from `0c452a0`. Run by hand; no CI run has passed on it yet.
- **Bears on** [E57-T02](../tickets/E57-T02-term-fingerprint.md) and RULE-57-02; for [E57-T01](../tickets/E57-T01-patterns-decision.md)'s open question of a build without the similarity model, and for Epic 28.

Every number below is a whole-number count from seeded synthetic records under a made-up key. The lines in the blocks are lines of `spikes/term-fingerprint/figures.txt`, which a test holds to a fresh run and to this page. Nothing here changes a shipped rule, and the spike adds the fingerprint to no tool result.

## 1. The answer

A fingerprint of term ids finds a near-whole copy of a longer record, and nothing else.

- On records of 10 to 80 words that are unlike each other, a copy with a tenth of its words changed is within 12 bits in 177 to 193 of 200, with no record falsely matched unless half the words are common ones. The test model, at 90 hundredths, finds 195 to 200 of 200 with none falsely matched.
- On the assistant eval's own records, which are short (a median of 11 terms) and built from a few sentence forms, neither method tells an edited copy from another record of the same form, and where the two find about as many the fingerprint has several times the false matches.
- It does not find a part of a record pasted alone, a record with half its words changed, the same fact in other words, or anything across languages.
- It is small and quick: 8 bytes a record, and a search of 50,000 in 33 to 40 microseconds.
- It is a count of differing bits and no tree: the tree rule fails on 87,738 of 100,000 sampled triples.

So it could propose near-whole copies to `inferred[]` in a build with no similarity model, and would propose little else. It is no stand-in for the test model, and the test model is itself only the correctness model. Whether any build leaves the similarity model out stays the owner's question.

## 2. What was measured

The rule is the ticket's: for each of 64 positions, add 1 for each distinct term id of a record whose bit there is set and subtract 1 otherwise; the fingerprint's bit is set where the sum is above 0; two fingerprints differ by the number of bits that differ. The ids are the keyed term ids of the [recall contract](../../../../docs/contracts/recall.md), section 1.3, and a position is a bit of an id's first eight bytes. The spike's README gives the rule in full, and `vectors.json` its cases, which a Python reference and the Rust crate both produce.

The other side is `TestModel` of `pneuma-similar`, with `hundredths` between two entries, as the similarity contract defines them. Both compare a query with every record, with no approximate index.

Two sets of records:

1. **The eval's records.** The 552 turns of [Epic 47](../../epic-47-assistant-eval/README.md)'s synthetic person at its defaults (seed 47, 92 periods, six turns each). A record is a turn as the eval's harness gives it to its baselines: the person's words, the outside page a tainted turn read, and the reply.
2. **The spike's own seeded set.** Seven groups of 200 records, each record a number of different made-up words, a share of them drawn from 40 common words and the rest from 4,056 others. This is the spike's, not the eval's: the eval's records are all short and alike, so they cannot show what length and common words do.

The eval plants facts that the person states again; it plants no pastes and no edited copies. Those queries are **made here from the eval's records**, by fixed rules, and that is what the `eval-paste-…` and `eval-word-…` lines measure:

| Task | The query | A true copy |
|---|---|---|
| `eval-restated` | A turn that states a fact | Another turn stating the same fact, by the eval's own events |
| `…-same-words`, `…-other-words` | The same | Those of them with the same words from the person, or with other words |
| `eval-paste-whole` | A whole turn | Any turn with that text |
| `eval-paste-reply`, `eval-paste-words` | A turn's reply alone; the person's words alone | Any turn with that reply; with those words |
| `eval-word-changed`, `eval-word-dropped` | A whole turn with one word replaced by a word no record holds; with one word taken out | Any turn with the unedited text |
| `set-…-changed-K` | A record with K of its words replaced by words no record holds | That record |

A query matches a record when at most so many bits differ (0, 2, 4, 6, 8, 10, 12 or 16), or when the hundredths are at least so many (100, 98, 95, 90, 85, 80, 70 or 60). `found` is the number of queries with a true copy among their matches. `false` adds up, over the queries, the matches that are not a true copy, and `queries_with_false` counts the queries with at least one. `loosest-with-no-false` is the loosest of those settings at which no query has one.

On the eval's records a false match is often another turn of the same sentence form about another fact. It is still false: proposed as a copy, it would be the wrong record.

## 3. The eval's records

```text
eval seed=47 periods=92 turns=6 records=552 terms min=6 median=11 max=24
eval different texts=416 term-id-sets=416 fingerprints=415
```

Of the 552 turns, 416 have different texts, and two of those 416 share a fingerprint though their words differ. So 0 differing bits does not show a copy.

**A whole paste.** Always found, by both. It is also always found by comparing the term ids themselves, with plain code and no fingerprint.

```text
eval-paste-whole fingerprint bits<=0 found=552/552 false=2 queries_with_false=2
eval-paste-whole fingerprint bits<=2 found=552/552 false=202 queries_with_false=135
eval-paste-whole test-model hundredths>=100 found=552/552 false=462 queries_with_false=215
eval-paste-whole test-model hundredths>=98 found=552/552 false=470 queries_with_false=220
```

The test model's 462 at 100 hundredths are records whose entries match exactly though their words differ, as two different words can fall into the same one of its 64 buckets. At 2 bits the fingerprint already matches 202 records that are not the copy.

**One word changed or dropped.** With a median of 11 terms, one changed word is a large share of a record's votes.

```text
eval-word-changed fingerprint bits<=4 found=82/552 false=423 queries_with_false=94
eval-word-changed fingerprint bits<=8 found=390/552 false=10108 queries_with_false=353
eval-word-changed fingerprint bits<=12 found=533/552 false=36684 queries_with_false=454
eval-word-changed test-model hundredths>=95 found=396/552 false=2736 queries_with_false=195
eval-word-changed test-model hundredths>=90 found=552/552 false=21049 queries_with_false=420
eval-word-dropped fingerprint bits<=0 found=227/552 false=0 queries_with_false=0
eval-word-dropped fingerprint bits<=8 found=442/552 false=17518 queries_with_false=379
eval-word-dropped test-model hundredths>=95 found=552/552 false=3070 queries_with_false=258
```

Where the two find about as many (390 and 396 of 552), the fingerprint has 10,108 false matches and the test model 2,736. Neither is usable here: every setting that finds most copies also matches thousands of other records. The 227 found at 0 bits when a word is dropped are turns where the dropped word stands elsewhere in the turn too: the fingerprint counts distinct ids, so it cannot see a repeat, or the order of words, at all.

**A part pasted alone.** The reply without the person's words, or the words without the reply.

```text
eval-paste-reply fingerprint bits<=4 found=17/552 false=25 queries_with_false=15
eval-paste-reply fingerprint bits<=8 found=123/552 false=2173 queries_with_false=128
eval-paste-reply test-model hundredths>=80 found=408/552 false=655 queries_with_false=185
eval-paste-reply fingerprint loosest-with-no-false bits<=2 found=9/552
eval-paste-reply test-model loosest-with-no-false hundredths>=95 found=30/552
eval-paste-words fingerprint bits<=8 found=202/552 false=4973 queries_with_false=221
eval-paste-words test-model hundredths>=90 found=207/552 false=1405 queries_with_false=131
```

A part of a record has other votes than the whole, so its fingerprint is far from the whole's. The fingerprint finds a part only at settings that match far more wrong records than right ones.

**The same fact stated again.** The eval's own near-copies.

```text
eval-restated fingerprint loosest-with-no-false bits<=6 found=115/135
eval-restated test-model loosest-with-no-false hundredths>=90 found=121/135
eval-restated-same-words fingerprint bits<=0 found=111/120 false=0 queries_with_false=0
eval-restated-same-words fingerprint loosest-with-no-false bits<=6 found=115/120
eval-restated-same-words test-model loosest-with-no-false hundredths>=90 found=120/120
eval-restated-other-words fingerprint loosest-with-no-false bits<=6 found=0/135
eval-restated-other-words test-model loosest-with-no-false hundredths>=90 found=24/135
eval-restated-other-words fingerprint bits<=12 found=44/135 false=109 queries_with_false=50
eval-restated-other-words test-model hundredths>=80 found=95/135 false=17 queries_with_false=14
```

Of 135 turns whose fact is stated in another turn, 120 have such a turn with the person's very words, and 111 of those are at 0 bits: these are whole repeats. Stated in other words, the fingerprint finds none of 135 with no false match, and the test model 24. Neither reads meaning; that is the real model's work.

## 4. The spike's own set: length and common words

Each line is 200 queries against that group's 200 records. `n` is the number of words in a record, `c` the percent of them that are common words, and `changed-K` the number replaced.

**A tenth changed** (one word of 5).

```text
set-n5-c20-changed-1 fingerprint bits<=8 found=25/200 false=0 queries_with_false=0
set-n5-c20-changed-1 fingerprint bits<=12 found=117/200 false=1 queries_with_false=1
set-n5-c20-changed-1 test-model hundredths>=80 found=200/200 false=1 queries_with_false=1
set-n10-c20-changed-1 fingerprint bits<=8 found=121/200 false=0 queries_with_false=0
set-n10-c20-changed-1 fingerprint bits<=12 found=193/200 false=0 queries_with_false=0
set-n10-c20-changed-1 test-model hundredths>=90 found=200/200 false=0 queries_with_false=0
set-n20-c20-changed-2 fingerprint bits<=12 found=188/200 false=0 queries_with_false=0
set-n20-c20-changed-2 test-model hundredths>=90 found=195/200 false=0 queries_with_false=0
set-n40-c20-changed-4 fingerprint bits<=8 found=104/200 false=0 queries_with_false=0
set-n40-c20-changed-4 fingerprint bits<=12 found=177/200 false=0 queries_with_false=0
set-n40-c20-changed-4 fingerprint bits<=16 found=200/200 false=2 queries_with_false=2
set-n40-c20-changed-4 test-model hundredths>=90 found=199/200 false=0 queries_with_false=0
set-n80-c20-changed-8 fingerprint bits<=12 found=183/200 false=0 queries_with_false=0
set-n80-c20-changed-8 test-model hundredths>=90 found=200/200 false=0 queries_with_false=0
```

From 10 words up, 12 bits finds 177 to 193 of 200 with none falsely matched, and 16 bits finds all with a few. The third audit's own trial reported 88% of near-copies found with none falsely matched on records of 40 terms; 177 of 200 at 40 words is that size of figure, though its records and setting were not given, so this agrees with it and does not reproduce it. The test model finds 195 to 200.

**Half changed.**

```text
set-n10-c20-changed-5 fingerprint bits<=16 found=35/200 false=19 queries_with_false=19
set-n40-c20-changed-20 fingerprint bits<=12 found=2/200 false=0 queries_with_false=0
set-n40-c20-changed-20 fingerprint bits<=16 found=32/200 false=3 queries_with_false=3
set-n40-c20-changed-20 test-model hundredths>=70 found=104/200 false=1 queries_with_false=1
set-n80-c20-changed-40 fingerprint bits<=16 found=22/200 false=4 queries_with_false=4
set-n80-c20-changed-40 test-model hundredths>=80 found=72/200 false=0 queries_with_false=0
```

A record that shares half its words with another is, to the fingerprint, nearly as far as an unrelated one. The test model finds some, more as records grow.

**Unrelated records**, every pair of a group's 200:

```text
set-n5-c20 unrelated pairs=19900 bits min=15 twentieth=25 median=32 hundredths median=0 nineteen-twentieths=33 max=84
set-n40-c20 unrelated pairs=19900 bits min=15 twentieth=24 median=31 hundredths median=42 nineteen-twentieths=55 max=74
set-n80-c20 unrelated pairs=19900 bits min=14 twentieth=24 median=30 hundredths median=60 nineteen-twentieths=69 max=81
set-n40-c0 unrelated pairs=19900 bits min=14 twentieth=25 median=31 hundredths median=39 nineteen-twentieths=52 max=70
set-n40-c50 unrelated pairs=19900 bits min=11 twentieth=21 median=28 hundredths median=55 nineteen-twentieths=67 max=79
```

Unrelated fingerprints sit near 32 bits apart whatever the length, and one pair in twenty is within 21 to 25. So the room between a copy and a stranger is narrow: a limit must be near 12, and 16 already lets strangers in.

## 5. Where it fails

1. **Short records.** Each term is one vote, and with few votes many positions are a vote from a tie, so one changed word flips many bits. At 5 words, one word changed is found in 25 of 200 at 8 bits and 117 at 12, where the test model finds all 200 at 80 hundredths. The eval's turns are not much longer, at a median of 11 terms.

   ```text
   set-n5-c20-changed-1 fingerprint loosest-with-no-false bits<=10 found=70/200
   eval-word-changed fingerprint loosest-with-no-false bits<=0 found=1/552
   ```

2. **Shared common words.** Every term votes alike, a rare name and a common word, so common words pull strangers together. With half the words common, 12 bits has false matches where the other groups have none, and 16 bits has 81.

   ```text
   set-n40-c0-changed-4 fingerprint bits<=16 found=200/200 false=3 queries_with_false=3
   set-n40-c50-changed-4 fingerprint bits<=12 found=181/200 false=2 queries_with_false=2
   set-n40-c50-changed-4 fingerprint bits<=16 found=200/200 false=81 queries_with_false=47
   set-n40-c50-changed-4 fingerprint loosest-with-no-false bits<=10 found=145/200
   set-n40-c50-changed-4 test-model loosest-with-no-false hundredths>=80 found=200/200
   ```

   The eval's turns share whole sentence forms, which is the same failure at its worst (section 3).

3. **Another language.** A statement and its translation share only a made-up name, if that, and are as far apart as two unrelated statements: 27 to 35 bits against 28 to 37. The test model does no better (10 to 28 hundredths); only a model of meaning could.

   ```text
   language translated-1 terms=11/9 shared=3 bits=33 hundredths=26
   language translated-2 terms=10/11 shared=1 bits=31 hundredths=28
   language translated-3 terms=7/9 shared=0 bits=27 hundredths=18
   language translated-4 terms=8/10 shared=0 bits=35 hundredths=10
   language unrelated-english-1-2 terms=11/10 shared=1 bits=29 hundredths=19
   language unrelated-english-3-4 terms=7/8 shared=1 bits=28 hundredths=11
   ```

   In a script written without spaces, where the term normaliser makes each character a term, unrelated sentences share the characters every sentence is built with and come closer than unrelated sentences in English do: 15 to 25 bits, so a limit of 16 already matches two of these six pairs.

   ```text
   language unrelated-unspaced-1-2 terms=11/10 shared=6 bits=15 hundredths=58
   language unrelated-unspaced-2-3 terms=10/10 shared=5 bits=15 hundredths=51
   language unrelated-unspaced-3-4 terms=10/14 shared=2 bits=25 hundredths=37
   ```

4. **A part of a record, or half of one.** Sections 3 and 4: a reply pasted alone, or a record with half its words changed, is not found at any setting that keeps strangers out.
5. **Order and repeats.** It reads distinct ids, so the same words in another order, or with a word repeated, are the same fingerprint.
6. **It can collide.** Two different records of the eval share one. Nothing may treat 0 bits as equality.

## 6. Size and time

```text
size eval records=552 fingerprint_bytes=4416 test_model_index_bytes=75162
size records=50000 fingerprint_bytes=400000
```

Eight bytes a record: 400,000 bytes for 50,000 records, the audit's figure. The test model's index file for the eval's 552 records is 75,162 bytes, 17 times the fingerprints' 4,416. The design's lead similarity model adds about 470 MB before any index ([design](../../../../docs/design.md), section 7).

Times, by hand on one machine (a 2019 laptop, 2.3 GHz, one thread, an optimised build, with other builds running beside it), six runs of `term-fingerprint-figures --times` over 50,000 seeded records of 40 words. They are in no test and will differ elsewhere.

| | Fingerprint | Test model |
|---|---|---|
| Building all 50,000 | 3,231 to 4,043 ms, of which the vote itself 99 to 118 ms | 872 to 1,043 ms |
| One query against all 50,000 | 33,455 to 40,284 ns | 6,044,526 to 8,106,711 ns |

Nearly all of the fingerprint's build is working out 2,000,000 keyed term ids, which the exact index already holds for every record; from ids in hand, the vote takes about 2 microseconds a record. A query is about 180 to 200 times quicker than the test model's, since it compares one 64-bit number where the test model multiplies out 64 counts.

## 7. It is no tree

```text
tree-rule eval records=552 triples=100000 broken_as_drawn=29143 broken_in_some_order=87738
tree-rule set-n40-c20 records=200 triples=100000 broken_as_drawn=29992 broken_in_some_order=89347
```

In a tree, of the three distances between three records the two largest are equal. For differing bits they almost never are: on 100,000 sampled triples the largest is above both others in 87,738 (the eval's records) and 89,347 (the seeded set). Counting only the triples where the difference between the first and third record drawn is above both others gives 29,143 and 29,992, which is the size of the audit's 29,810; the audit did not say which way it counted. `the_tree_rule_fails_on_sampled_triples` holds that it fails, and `vectors.json` carries three fingerprints at 1, 1 and 2 bits that no tree holds.

So differing bits never group records, never order a record tree, and never stand in for shared-category depth, which is a tree distance and is computed from places, not words.

## 8. What any later use must keep

The spike wires the fingerprint into nothing, and a test holds that no manifest and no Rust file outside it names it. A ticket that would use it keeps the similarity half's rules:

- **`inferred[]` alone.** Its matches are candidates labelled inferred. No hit, rule, grade or record tree reads a fingerprint or a bit count. Similarity is never evidence ([design](../../../../docs/design.md), section 9).
- **Sealed at rest.** It shows that two records share words, as the similarity index can, and the fingerprint of a one-word record is the first eight bytes of that word's term id (`vectors.json`, `one-word`).
- **Rebuilt from the log.** Derived, and never the only copy of anything; stale under a new term key or term normaliser version.
- **Erased with its record**, in every copy, as the similarity index's entries are.
- **A count of differing bits, never a tree distance** (section 7).
- **One vault.** Fingerprints under two keys cannot be compared.

## 9. Limits of this finding

- The eval's records are one seeded person at default parameters, and its pastes and edited copies were made here, not planted by the eval.
- The seeded set draws words evenly; real text does not, and real common words are far more common than a fifth or a half of 40.
- The comparison is with the test model, which hashes words and is not a model of meaning. Nothing here measures the real similarity model.
- The translated sentences are four made-up pairs in two languages and four sentences in one unspaced script: enough to show the failure, not to size it.
- The times are one machine's, by hand.
- Only one way of reading positions from an id was tried (its first eight bytes), with every term voting alike. Weighting rare terms more would need a count of records per term, which the fingerprint would then depend on; that was not tried.

## 10. Clean room

The third audit noticed this pattern in another tool. Nothing here is copied from or linked to that tool, none of its source or documentation was read for this spike, and neither it nor its engine is a dependency. The rule is the ticket's sentence, and the vectors, the reference and the measurements are this repository's own.
