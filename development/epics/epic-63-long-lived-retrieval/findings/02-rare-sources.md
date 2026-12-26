# Finding 02 · Independent support for old single mentions

The independent reader recovered **4 of 12 distinct facts at age 23, 5 at age 92 and 6 at age 456**. The highest result was 50%, below the strict >60% target, which would require at least 8 of 12. The facts about Nivra, Pelru, Cendar and Ombrin survived all three cuts. Separately captured observations for Jalvek at age 92 and Tezri at age 456 accounted for the two later gains.

## Matched comparison

Twelve invented subjects each stated one fact once. The corpus used allergies, devices and standing instructions, with two question formulations per subject and predicate. An observer's separately written script supplied some confirmations, some incomplete paths and one disagreement. The source age is the age in four-day periods of the original statement. Each cut scores all 12 distinct targets and 24 questions. A fact is counted once if either formulation recovers it. The answer key is used by the scorer after retrieval.

All four readers used the same question and primary log cut, with a 1,024 estimated-token budget. The checked window admits a primary pair only if its whole turn fits in the newest contiguous window. The checked ordinary reader uses shipped exact recall for the primary reply. The retained-pair control reads a current primary pair even after it fades from ordinary recall. The independent reader requires a matching observer pair too and charges both whole turns. The window and ordinary arms are measured here with the same current primary-pair checks as the retained arm. A raw window can contain a paste.

| Age | Checked window facts / questions | Checked ordinary facts / questions | Retained pair facts / questions | Independent facts / questions | Independent questions withheld |
|---:|---:|---:|---:|---:|---:|
| 23 | 0/12 · 0/24 | 0/12 · 0/24 | 11/12 · 22/24 | 4/12 · 8/24 | 16/24 |
| 92 | 0/12 · 0/24 | 0/12 · 0/24 | 11/12 · 22/24 | 5/12 · 10/24 | 14/24 |
| 456 | 0/12 · 0/24 | 0/12 · 0/24 | 11/12 · 22/24 | 6/12 · 12/24 | 12/24 |

The independent reader gained 4, 5 and 6 facts and 8, 10 and 12 questions against **each** checked window and ordinary baseline, with zero paired losses. Against the retained pair it gained zero and lost 7, 6 and 5 facts and 14, 12 and 10 questions. The four arms returned zero wrong values in this panel. Among targets with two eligible pairs at the cut, the independent reader recovered **4/5, 5/6 and 6/7 facts**. Dalmir had two eligible pairs with different values at every cut and stayed in each denominator. The all-target denominator includes missing, late, Thin, unbound and conflicting evidence.

## What qualified as support

Each path wrote a prompt and a displayed reply through the capturer into its own throwaway vault, with different fixture people, clients and sessions. A separate fixture origin ledger binds the authored assertion to the exact prompt and reply record ids. A copied assertion keeps its original author even when recaptured using observer wording. The reader requires a binding for each pair and different known authors for independent support. Each path's reply must name its own prompt and agree on subject, predicate and value. The reader checks stored scope and client, both record ids and live bytes, the prompt's keyed transcript binding and both grades. Each citation must be Established or Durable. A prompt, its reply and the transcript witness count as evidence of one source assertion.

The replay rebuilt both indexes and folds, reapplied external transcripts at their original log positions and used the same external origin bindings. The tests compare answers, grades and cut positions before and after repeated reads. Reads leave the log head unchanged.

- A checked correction in the person's own words changed a disputed value to one independently observed. A matching late paste added no support. An older conflicting assertion pasted later led the independent reader to withhold one correct value that the retained pair still returned. Withdrawing the paste restored the answer. Plain conflicting statements remained unresolved.
- Withdrawing or erasing either the prompt or the reply in either vault blocked the independent answer in all eight cases, including after replay. When the observer was closed, the retained primary pair could still serve its own live records. The prompt-withdrawal cases use the existing lower-level vault act because capture refuses withdrawal of a prompt.
- A mismatched prompt and reply, the wrong subject or predicate, a Thin source and an unbound transcript could not produce an independent answer.
- The regression recaptures a primary assertion with eligible records and observer wording. It failed before origin checking because the reader returned the copied value as independently supported. With the binding check, it withholds for the copied origin, the unknown origin and an observer binding attached to the wrong pair. It serves the value when a separately bound observer agrees.

## Reproduce and scope

Run `cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources -- --nocapture`. The [focused test](../../../../spikes/assistant-eval/tests/rare_sources.rs) prints paired counts at each age. The lifecycle and import controls are separate from the twelve-fact denominator.

This is one small scripted corpus with explicit subject labels and fixed question and statement wordings. The experiment trusts the synthetic origin ledger to say who authored each assertion. Its record-id binding checks the fixture's attribution. Real provenance authentication and detecting a real observer repeating another account remain unmeasured. The fixtures write only records available at each cut. The clocks jump between those cuts, and the noise displaces the window once. The ages are repeated measurements of the same histories. Population recall, false-response rates, context savings, physical restore and live capture remain unmeasured.

The setup follows [E60-T02's retention replay](../../epic-60-retention-and-abstention/findings/02-replay.md), [E60-T04's separate fact and question counts](../../epic-60-retention-and-abstention/findings/04-longitudinal.md) and [E59-T10's weaker-source rule and doubt controls](../../epic-59-order-and-fact-axes/findings/10-paired-sources.md). The earlier cohorts and results remain separate.
