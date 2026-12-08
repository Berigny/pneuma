# Finding 02 · AGENTS.md allows only synthetic data in tests

- **Kind** Constraint from the repository rules, with an open decision.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E21-T01, E21-T02, RULE-21-01, RULE-21-03 and CLAIM-21-02.

## What was checked

- "Data" in [AGENTS.md](../../../../AGENTS.md#data).
- The similarity and labelling rows of [foundation 11](../../../../docs/foundation.md#11-deferred), and the matching rows of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items).
- Items 3 and 8 in [design 12](../../../../docs/design.md#still-to-decide).

## What was found

| Source | What it says |
|---|---|
| AGENTS.md | Spikes and tests use synthetic data only: scripted chats in throwaway projects. Never commit real conversations or personal details. |
| Foundation 11 | The model choice needs Mac timings and real text; the floor needs labelled results. Quote-limit labelling needs a person labelling at least 300 pairs. |
| Foundation 8.1 | What stays outside the foundation: the model choice on real text, the inferred floor and its step, and hand-labelling 300 pairs. |
| Design 12 item 8 | Calibrate the 12 words and the three-record skip by hand-labelling at least 300 reply and record pairs; zero false uses bounds the rate below 1% at 95% confidence. Calibrate the 0.01 similarity step too. |

## Consequence

The plan's deferred rows ask for real text, where AGENTS.md allows only synthetic data. This epic does not settle that. The owner decides which text the tests use and records it in `docs/decisions.md`, and the reviewer asserts `test-text-approved` before [E21-T01](../tickets/E21-T01-model-comparison.md) or [E21-T02](../tickets/E21-T02-quote-labelling.md) starts. Whatever the text, it stays out of the repository: only counts, timings and labels with no content are committed.
