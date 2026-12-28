# E68-T05 · What the subject walk contributes

In the [48 independent wording controls](04-panel.md), the new wording and source checks together gained nine supported answers and lost one relative to the [earlier checker](../../epic-67-blind-recall/findings/05-support.md). The nested walk explained the decisions. It had no additional supported answers over a flat check using the same interpretation and vetoes. Keep the directory experimental.

## Matched outcomes

| Reader | Cited answers / 25 | Missed / 25 | Correct silence / 23 | Unsupported releases / 48 |
|---|---:|---:|---:|---:|
| Earlier checker | 6 | 19 | 23 | 0 |
| New flat check | 14 | 11 | 23 | 0 |
| Subject walk, direct | 14 | 11 | 23 | 0 |
| Subject walk, indexed | 14 | 11 | 23 | 0 |

The 14 include five of six simple positives, five of five nested positives and four of four corrections. None of the five rare or five paraphrased positives passed. All nine gains were nested readings or explicit corrections. The new rule for unrecognised text lost one simple answer. Even a harmless sentence beyond the grammar leaves a possible objection. The rare controls contain intervening narration. Refusing all unrecognised statements blocks useful answers over time. Investigate how to establish that a statement is unrelated without ignoring indirect corrections.

Both walk variants derived the same packets and traces on every question. Nineteen questions reached the engine, eleven with multiple levels. Other questions failed earlier, including cases with no checked positive candidate. Four public cases put a contrary assertion, doubt, denial or correction outside the shortlist. Each withheld. Only the full key, including citation, counts. No key or expected group enters a reader.

## Interpreting an assertion

The fixture assumes one known speaker with live text in a single context. A finite [parser](02-interpret.md) proposes the field, path, polarity and span from ordinary words. Check the literal, history order, scope and live evidence before exposing a packet. The [correction graph](../../epic-69-selective-continuity/findings/02-changes.md) checks all exact reports outside and inside the shortlist. In chronological text, an unanchored link or a new report of a superseded value also stops release. This adapter distinguishes new reports by turn ID.

Each level of [the walk](01-passes.md) asks whether a source identifies the referent and supports its relationship. A held parent is needed at the next level. Constraint records the checked requirements and gaps. Adaptation shows whether an objection defeated the proposed use. For example, doubt about a badge in West can block a proposed colour for Cedar in West. The same spelling under East cannot supply that premise. Replacing a value uses the second frame at the leaf. The observation here is the speaker's explicit report of the change. No independent operation in the world has been verified.

The direct and indexed walks share exactly the same premises. The flat check inspects the entire cut and applies the same vetoes without emitting passes. These are rule-engine and parser trials. Neither subject keys nor speaker identities are authenticated outside the fixture.

## Linked questions

A separate [developmental comparison](../../../../spikes/blind-recall/subject-trials.md#e68-t05-additional-controlled-comparison) asks about a subject whose key comes from a checked assertion about its parent. For example, identify the lab in West, then the station in that lab, then the badge colour for that station. Every step needs its own eligible citation. Never join by display name alone. Failure at any step withholds all intermediate values.

With one through six links the literal reader could answer none of 12 positives. Resolving the references in order supplied all 12 with the exact citation chains, including six explicit corrections. All 36 missing, disputed, sibling-only, denied, unshortlisted and erased challenges withheld. Direct resolution with the flat check produced the same results as both walks. This demonstrates the benefit of resolving references on deliberately composed examples. It cannot isolate an accuracy advantage for the rule engine or the index. Keep these 48 checks separate from the wording panel and the sealed E67 comparison.

## Costs and reproduction

On one local Windows run, median elapsed microseconds per wording question were 16.5 earlier, 77.3 flat, 355.3 direct walk and 326.0 indexed walk. These are twelve rotated batches of all 48 after warm-up. They include parsing, any per-question directory build and deriving any trace. They exclude external retrieval and answer generation. The [50,000 visit diagnostic](03-directory.md) measures a different case with repeated lookups. No production speed claim follows.

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_walk_trial.py' -v
python3 -I -B -c "import sys, runpy; sys.path.insert(0,'spikes/blind-recall'); runpy.run_module('walk_trial',run_name='__main__')"
```

All examples are synthetic and public. The fixture uses fixed candidates, a bounded grammar, a maximum of eight levels and an explicit key convention. The panel was available for inspection during integration. This is a diagnostic comparison. Reassess any broader wording and parsing changes on fresh histories.
