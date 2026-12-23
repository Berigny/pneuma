# A fingerprint of term ids

The spike of [E57-T02](../../development/epics/epic-57-borrowed-patterns/tickets/E57-T02-term-fingerprint.md), outside the shipped crates. It asks whether 64 bits counted from a record's keyed term ids could stand in for the similarity half when no similarity model is there. It is wired into nothing: no crate depends on it, and it writes no file, record or log entry. The crate is its own workspace with its own lock file and reads the workspace's crates by path. Every word in it is made up.

The findings, with every figure, are in [02-term-fingerprint.md](../../development/epics/epic-57-borrowed-patterns/findings/02-term-fingerprint.md). In short: it finds a near-whole copy of a longer record and nothing else, and it is weaker than the test model wherever the two can be compared.

| File | What it is |
|---|---|
| `src/fingerprint.rs` | `Fingerprint`, and `Fingerprints`: fingerprints by record id, in memory |
| `src/figures.rs` | The comparison with the test model of `pneuma-similar`, as whole numbers |
| `src/bin/figures.rs` | `term-fingerprint-figures`: the report, or with `--times` this machine's times |
| `figures.txt` | The report, which `tests/figures.rs` holds to a fresh run |
| `ref/fingerprint.py` | The rule a second time, in Python's standard library; it writes `vectors.json` |
| `vectors.json` | Inputs and expected fingerprints: 8 sets of votes, 11 texts, 5 pairs and 3 fingerprints no tree holds |
| `tests/fingerprint.rs` | The vectors, the rule's edges, the map's rebuild and erasure, and the tree rule failing |
| `tests/apart.rs` | No float, nothing depends on the spike, and it writes nothing |
| `tests/figures.rs` | `figures.txt` is a fresh report, and every figure quoted here or in the findings is a line of it |

```sh
cargo test --manifest-path spikes/term-fingerprint/Cargo.toml --locked
python3 -I spikes/term-fingerprint/ref/fingerprint.py --check
cargo run --manifest-path spikes/term-fingerprint/Cargo.toml --locked > spikes/term-fingerprint/figures.txt
cargo run --release --manifest-path spikes/term-fingerprint/Cargo.toml --locked -- --times
```

CI's `vectors` job runs the first two.

## The rule

A record's terms are term normaliser v1's (`pneuma_recall::terms`), and each term's id is its keyed id (`TermId::of`; [recall contract](../../docs/contracts/recall.md), section 1.3): 16 bytes that no one can make or test without the vault's term key. The fingerprint reads the distinct ids, so a repeated word counts once and the order of words counts for nothing.

1. An id's vote is its first eight bytes as one number, the first byte highest. Position `p`, 0 to 63, is the bit worth 2^p.
2. For each position the sum starts at 0, gains 1 for each id whose bit there is set and loses 1 for each whose bit is clear.
3. The fingerprint's bit is set where the sum is above 0. A tie leaves it clear.
4. A record with no terms has no fingerprint, and matches nothing.
5. Two fingerprints differ by the number of their 64 bits that differ, 0 to 64.

Whole numbers only: the crate denies float arithmetic and a test finds no float in its sources. A fingerprint holds no word and no term id. It is derived: the same records under the same key and the same term normaliser give the same fingerprints, so it can always be made again from the log.

`Fingerprints::near` compares a query with every fingerprint held, with no approximate index, and orders by differing bits and then by record id as bytes, as the similarity contract orders by hundredths and then id.

## What was measured

Two sets of records, both synthetic, and the report says which is which:

- **The assistant eval's records** (`eval…` lines): the 552 turns of [Epic 47](../../development/epics/epic-47-assistant-eval/README.md)'s person at its defaults (seed 47), each as the eval's harness gives it to its own baselines: the person's words, any outside page the turn read, and the reply. The eval plants restated facts; it plants no pastes. So the paste and edited-copy queries are **made here from its records** by fixed rules: the whole turn, the reply alone, the person's words alone, one word replaced by a word no record holds, one word dropped.
- **The spike's own seeded set** (`set-n…` lines): 200 records for each of seven groups, of 5 to 80 different made-up words with none, a fifth or half of them drawn from 40 common words. Each record has one copy with a tenth of its words replaced and one with half replaced. The eval's records are all short and built from a few sentence forms, so they cannot show how length and common words matter; this set does.

A query matches a held record when at most a given number of bits differ, or, for the test model, when their hundredths are at least a given number. `found` counts the queries with a true copy among their matches; `false` adds up the matches that are not one; `queries_with_false` counts the queries with at least one.

```text
eval seed=47 periods=92 turns=6 records=552 terms min=6 median=11 max=24
eval different texts=416 term-id-sets=416 fingerprints=415
eval-paste-whole fingerprint bits<=0 found=552/552 false=2 queries_with_false=2
eval-word-changed fingerprint bits<=8 found=390/552 false=10108 queries_with_false=353
eval-word-changed test-model hundredths>=95 found=396/552 false=2736 queries_with_false=195
set-n40-c20-changed-4 fingerprint bits<=12 found=177/200 false=0 queries_with_false=0
set-n40-c20-changed-4 test-model hundredths>=90 found=199/200 false=0 queries_with_false=0
set-n5-c20-changed-1 fingerprint bits<=12 found=117/200 false=1 queries_with_false=1
set-n5-c20-changed-1 test-model hundredths>=80 found=200/200 false=1 queries_with_false=1
set-n40-c20-changed-20 fingerprint bits<=12 found=2/200 false=0 queries_with_false=0
size eval records=552 fingerprint_bytes=4416 test_model_index_bytes=75162
size records=50000 fingerprint_bytes=400000
tree-rule eval records=552 triples=100000 broken_as_drawn=29143 broken_in_some_order=87738
```

Read plainly:

- **A whole copy** is always at 0 bits, but plain code already finds a whole copy by comparing the term ids themselves, and 0 bits is no proof of one: two of the eval's 416 different records share a fingerprint.
- **On records of 10 or more words that are unlike each other**, a copy with a tenth of its words changed is within 12 bits in 177 to 193 of 200, with no false match unless half the words are common. The test model at 90 hundredths finds 195 to 200 of 200 there.
- **On the eval's own records**, short and alike in form, neither method tells a changed copy from another record of the same form, and the fingerprint is the worse of the two.
- **Short records, common words, another language, and a part of a record** are where it fails. The findings give each.

## What any later use must keep

The spike wires the fingerprint into nothing. These are requirements on any ticket that would, each already a rule of the similarity half ([design](../../docs/design.md), sections 7 and 9; [similarity contract](../../docs/contracts/similar.md)):

- **It feeds `inferred[]` and nothing else.** What it gives are candidates, labelled inferred. No hit, rule, grade or record tree reads it, and no bit count enters a rule. Similarity is never evidence: it proposes, and plain code and the rule engine confirm.
- **Sealed at rest.** A fingerprint shows that two records share words, as the similarity index can, and the fingerprint of a one-word record is the first eight bytes of that word's term id. It is stored only sealed, as the index's files are.
- **Rebuilt from the log.** It is derived and is never the only copy of anything. A new term key or a new term normaliser version makes every fingerprint stale, and they are made again from the log.
- **Erased with its record.** An erasure takes the record's fingerprint out, and a rebuild after it holds none for that record. `Fingerprints::erase` and its test show the shape in memory; nothing here is stored.
- **A count of differing bits, never a tree distance.** It never groups records and never stands in for shared-category depth. On 100,000 triples sampled from the eval's records the tree rule fails for 87,738, and `tests/fingerprint.rs` holds that it fails.
- **One vault.** Ids are keyed, so fingerprints from two vaults cannot be compared, and must not be.

## Where this came from

The third audit noticed the pattern in another tool ([synthesis](../../development/epics/epic-57-borrowed-patterns/findings/SYNTHESIS.md)). Nothing here is copied from or linked to that tool, and none of its source or documentation was read: the rule is written from the ticket's own sentence, and the vectors, the second implementation and every measurement are this repository's. The crate adds no dependency the workspace does not already use.
