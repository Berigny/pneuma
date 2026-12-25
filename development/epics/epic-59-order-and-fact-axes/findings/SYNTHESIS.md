# Evidence for Epic 59

A fourth audit, received on 2026-12-25, asks whether arithmetic on place paths can hold a person's facts and find them, starting from the [first run](../../epic-47-assistant-eval/findings/01-first-run.md) of Epic 47's eval. Its text is not in the repository: it uses internal terms that the scan refuses. It rejects two of its own candidates, keeps record codes for divisibility and verification alone, and proposes one new structure. Its order of work is to measure the Epic 52 prototypes first.

Checked here on 2026-12-25:

- **Where the misses are.** Its split of the vault's 695 misses equals the [first run](../../epic-47-assistant-eval/findings/01-first-run.md)'s table: 192 pastes that stayed Collapsed, 190 where the prompt holds the word and the reply does not, 141 faded, 93 cut by the limit of 20 hits, 52 rolled off and 27 where neither turn holds the word. Only the 93, 13.4%, can be reached by any order or index over records. The other 602 need a fact that outlasts its record, a prompt or a paste as a source, or a bridge from other words.
- **A range of one path adds nothing.** A place and all under it are one range of path numbers ([E55-T01](../../epic-55-place-paths/tickets/E55-T01-path-order.md)). The audit's first candidate returns the same records as that range on all 18,278 paths and their 702 places that hold others, so it is no new retrieval layer.
- **One number cannot stand for a set.** Its second candidate keeps a set of facts as the least common multiple of their codes. For codes 62 and 123 that is 7,626, which 82 also divides, though no fact has the code 82: the set answers yes for a fact it does not hold.
- **Path numbers do not add.** Adding the paths (20,1,1) and (15,2,1) slot by slot with carries gives (6,4,2), a place unrelated to either. [AGENTS.md](../../../../AGENTS.md) already says a path's number orders places and nothing more.

What it proposes is an index over derived facts, not records. Each fact gets a position on four axes: the place of the records it rests on, its subject, its predicate with its revision, and the day it holds from. Each axis is one sorted list of whole numbers, and a range on it is two searches. A question is first turned into ranges on one or more axes; similarity may propose beside them and the rules still confirm. A working set is then a union of ranges: the person's own current facts under each top-level block.

Three limits come with it. A question placed wrongly loses every fact outside its range if the place is the only filter, so a place may widen what is read and never be the sole filter. Whether a record is withdrawn or tainted cannot be read from a code, so the index is derived and every fact is re-checked against the log. And the same facts in plain sorted columns may do the same work with less: the index is kept only if it beats them on questions across subjects, about a past period, or about what changed, which the eval does not yet ask.

Its figures for the whole stack are projected, not measured: 796 to 840 of 1,046 probes recalled, 160 to 170 of 200 rare facts after three months, and 330 to 355 of 364 right abstentions. They assume a step from a question to a predicate, facts read from prompts and a real similarity model, none of which is built. Its lines for failure are adopted as lines to report against: paraphrased recall not above 35%, false answers on abstain probes above 5%, or plain columns doing the same with less. Its figures for other tools were not checked.

Two of the six causes are not this epic's to build. Recall's fuller order is foundation 3.3's and [E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md)'s, which waits on three handoffs; E59-T02 measures its word keys on the eval now. The 1,888 of 2,082 hits in seed 47's year that held exactly one query term are why. No common word is dropped from matching: MVP (i) keeps a term in 75% of records matching. Whether a prompt or a paste may be the source of a fact, and what makes two mentions one subject, are the owner's, in E59-T08, once [E52-T07](../../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) has figures.

[Roadmap disposition](../../../roadmap.md#0d-work-from-the-fourth-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## Facts to read

[E59-T09](09-stated-facts.md) gave the reader a predicate revision and a question list written from the script itself. With that help checked facts found 817 of 1,046 against the window's 618, kept 82 of 200 rare facts past three months and gave nothing false on a listed question. The 40 false answers that remain are all on questions outside the list. The coverage was given, so the result is a ceiling. It read the facts by a scan, with no index, which is the figure E59-T07 has to match. It leaves three questions for the owner: whether a reply's confirmation can support a fact, whether a replacing statement decides between two values, and which predicates last.

## What would overturn the handoff

With a switch off an eval figure changes, a range returns a fact the plain filter does not or misses one it returns, a question's place is the only filter, similarity or a place admits a fact, a tainted, withdrawn or erased record supports a fact, a word, subject or predicate is given a prime or a lattice place, one number stands for a set of facts, or a projected figure is reported as measured. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Check the owner's decisions, that each figure of the eval is byte-equal with every switch off, that the index returns exactly what a plain filter returns, that no question is answered from its place alone, and that every figure the audit projected is marked as measured or not measured. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
