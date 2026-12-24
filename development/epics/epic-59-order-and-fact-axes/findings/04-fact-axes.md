# Finding 04 · Four axes on facts

## Numbering chosen before implementation

- Place uses the fold's primary place in force on each cited record, via E55-T01's `Path::number` and inclusive `Path::range`. A fact with several sources can occur under several places. A missing place gives no place posting. Neither case changes the facts available to a query without a place.
- Subject uses the full HMAC-SHA256 of the domain label `lasting-facts-subject/0`, one zero byte and the exact UTF-8 subject, keyed with the vault's term key. Order its 32 bytes most significant first. The subject keyspace is flat. No subject lies below another. Neither case folding nor an alias is inferred.
- Predicate uses two whole numbers in order, revision zero of `lasting-facts-predicates/0` and the entry's zero-based position within that list. A date lead changes the claim's wording but leaves the underlying predicate and its revision alone.
- Day uses E52-T03's explicit nonnegative day, including zero and the maximum day. An undated claim has no day posting. A question about what held on a day first resolves that day against the log. A range on this axis then restricts the days on which those claims began.
- Ids are dense offsets in the snapshot's sorted list of distinct E52-T03 claim ids. The list travels with the index. A position orders its own axis only. All bounds are inclusive.

## What the comparison checks

The layouts agree on which already accepted facts a query selects. They make no decision about whether to answer. The input is the same checked table and all four readers return its offsets in ascending order.

| Reader | Construction and query |
|---|---|
| Scan | Inspect each held claim, checking place ancestry by the actual slots. |
| Four axes | Sort each list of (position, id) independently. Two binary searches give each requested slice. Intersect the id sets. |
| Plain columns | Sort once by place, subject, predicate, day and id. Keep parallel columns. Binary search the place interval when given and check the other columns directly. |
| One tree | Store those same tuples in a single ordered tree. Walk its place interval and check each remaining bound. |

The columns and tree reserve zero for no place, outside the valid path numbers. Equal endpoints select one position. A reversed interval selects nothing. Repeated matches on one axis cannot duplicate the output. The bytes compared on replay carry the ordered claim ids, then each sorted list, with lengths and offsets in big-endian order. Nothing writes those bytes into a vault.

## Sources and replay

`Snapshot::read` requires the fold and log to have the same head. Use one vault for all its inputs, including the text source, verifier and term key. As in E52-T07, only hook replies enter this experiment. E52-T03 reads them through E52-T02 and checks their source records. An extra proposal must pass E52-T02 again on every citation. E52-T03 resolves the whole set for the requested day before any range is applied. A conflict remains undecided even if the query would have hidden one side. Withdrawal, taint and erasure apply even to a question about the past.

The rows borrow the fold. When the log changes, drop the old read, update the fold and rebuild. This is a full rebuild experiment. The snapshot cannot authorise serving a hit after a source changes.

## Checks at the implementation

On the synthetic vaults, the [seven cases](../../../../spikes/lasting-facts/tests/axes.rs) passed locally. The checks included all 18,278 legal paths as both exact and descendant queries, all 16 subsets of axes on 96 generated statements, key and spelling changes, undated statements, days zero and the largest day, a conflict, a retraction, duplicate proposals, reversed proposal order and rebuilding the fold from the log. A failed vault check, prompt and unmatched paste supported no fact. With two cited sources, withdrawing either source must remove the joint claim. Taint, withdrawal and erasure each removed a single-source fact.

The [seed test](../../../../spikes/assistant-eval/tests/fact_axes.rs) passed on seeds 47 and 1 at 92 and 276 periods. Across 4,416 original turns no hook reply contained the literal middle of any supported wording. Thus none could yield a fact for this reader. The 22 matches in the [original rerun](../../epic-52-lasting-facts/findings/02-rerun.md) were pastes and remain excluded.

The dated extension supplied 102 additional hook replies, 14, 37, 14 and 37 in those four scripts. The test captured each of those replies and prompts verbatim in an isolated synthetic chat with a follow-up turn. It resolved each start day, required the matching source to hold then, and compared the four readers across all 16 subsets for that fact. This checks the layouts on the generated statements. It does not reproduce the entire mixed-session history or count retrieval successes. Run both commands in [E59-T04](../tickets/E59-T04-fact-axes.md).

## Unions of several ranges

The owner's paper, *Audit of p-Adic Fact-Set Representation and Retrieval for Pneuma*, questions 2–5 and 18, distinguishes one path hierarchy from four independently searchable axes. On a single path a closed ball selects a prefix. Several balls select a union of prefix ranges. A nested prefix adds no rows once its ancestor is included. Direct prefix matching therefore supplies a control without introducing arithmetic on record codes.

The spike's `find_any` intersects the restrictions inside each region and then takes a sorted, distinct union of snapshot offsets. For example, a request for one resident's home and another's visit must exclude the first resident's visit and the second's home. Pooling the resident and predicate lists before intersection would make those two errors. A historical query uses the requested valid day first. A range over old starting dates cannot restore a superseded fact. Tests compare the scan, sorted columns, tree and independent axes for both examples, duplicates, nested and empty ranges.

This checks the finite set operation. It does not test a language model or demonstrate gains over a recent window. The audit's projection of 796 to 840 hits in 1,046 and 160 to 170 rare hits in 200 assumes a populated eligible fact set. The [paired diagnostic](../../epic-60-retention-and-abstention/findings/01-diagnosis.md) shows why the current reader falls short. Hold evidence, budget, ranking and log cut fixed when comparing layouts. Then vary the range proposals separately and record the cases where they help, harm or do nothing. Do not let a failed proposal suppress ordinary retrieval.

## Limits

E59-T05 to T07 still have to test how questions select ranges, whether a working set keeps its answers and what the layouts cost. In particular, a query about a missing subject and one about an old, rarely repeated fact need separate controls against ordinary recall and the recent window. Do not keep the index on parity alone unless it demonstrably simplifies the same work. Reopen for any difference from the scan, changed replay bytes, retained ineligible source or change in source policy.
