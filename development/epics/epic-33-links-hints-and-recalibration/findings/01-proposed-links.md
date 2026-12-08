# Finding 01 · Similarity proposes and the rule engine confirms

- **Kind** Fact from the design's idle pass, rule engine and open items.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E33-T01 to E33-T03, RULE-33-01 to RULE-33-03 and CLAIM-33-01.

## What was checked

- [Design 5](../../../../docs/design.md#5-the-grade): what the idle pass proposes, and the three checked facts that confirm a link.
- [Design 7, the similarity half](../../../../docs/design.md#the-similarity-half) and [design 9](../../../../docs/design.md#inference-proposes-determinism-confirms): similarity proposes and never confirms.
- [Design 12](../../../../docs/design.md#still-to-decide), items 1 and 2, and [foundation 11](../../../../docs/foundation.md#11-deferred).
- [Design 9, what it decides](../../../../docs/design.md#what-it-decides): hints to models wait for phase 2 and a test.

## What was found

| Part | What the documents say |
|---|---|
| Proposals | The idle pass proposes links between records that share a category path, were used in the same turn, or are similarity neighbours. Similarity proposals wait for phase 2. |
| Confirmation | A proposed link counts only once the rule engine confirms it on a checked fact: a shared kind, a verified quote or citation, or the person's joint use. A shared mode alone confirms nothing. |
| Similarity | Labelled inferred, never evidence, and its scores never enter a rule. Once it proposes links, the run report lists the pairs and the model version, and a re-run reads them from the log. |
| Decay calibration | On real chats collected under the longest candidate setting, replay 1, 4 and 7-day periods with 2, 3 and 4 fade ticks, and keep the shortest setting that keeps 95% of later-cited records in recall (design 12 item 2). |
| Counting checks | Check the share of records at each grade at write, after one period and after 30 days, by replay, synthetic until real chats exist (design 12 item 1). |
| Hints | Hints to models on what to try next wait for phase 2 and a test showing models use them. They are never a gate. |

Design 12 items 1 and 2 need real chats, and [AGENTS.md](../../../../AGENTS.md#data) allows only synthetic data in tests and forbids committing a real conversation. How the chats are collected and where the replay runs is for the owner to settle before E33-T02.

## Consequence

E33-T01 adds similarity as a proposal source only. E33-T02 recalibrates by replay as a new rule version. E33-T03 waits for the owner's selection and ships hints only if its test shows models use them. [E33-T01](../tickets/E33-T01-similarity-proposed-links.md) · [E33-T02](../tickets/E33-T02-decay-recalibration.md) · [E33-T03](../tickets/E33-T03-model-hints.md)
