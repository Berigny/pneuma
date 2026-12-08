# Finding 03 · The decide and state crate contracts hand open questions to F8

- **Kind** Fact from the crate contracts' open questions.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E14-T01, E14-T03, E14-T05, RULE-14-01, RULE-14-05 and CLAIM-14-03.

## What was checked

- The [decide crate contract](../../../../docs/contracts/decide.md#open-questions), "Open questions", and [readings](../../../../docs/contracts/decide.md#readings) 3, 4, 16, 18, 19, 73, 74 and 80.
- The [state crate contract](../../../../docs/contracts/state.md#open-questions), "Open questions", and [readings](../../../../docs/contracts/state.md#readings) 6 and 32.

## What was found

| Question | Left to F8, and the ticket |
|---|---|
| Which hook tool names are which kind (decide.md, reading 19) | F8.1c maps each client's hook tool names to the six kinds of the evidence set's `tool` enum, and refuses a tool of no kind ([E14-T03](../tickets/E14-T03-taint-sources.md)). |
| The cut of a copy group past 128 turns (decide.md, readings 74 and 80; state.md, reading 32) | F8.1a lists a batch's groups from the log and cuts a larger one as the reference's `copy_group` does ([E14-T01](../tickets/E14-T01-turn-close.md)). |
| Where a model's claim and record carry their session (decide.md, readings 3, 4 and 16; state.md, reading 6) | F8.3 writes the agent's id as `agent:<session key>`, and settles before gate D whether the kinds gain a session member ([E14-T05](../tickets/E14-T05-model-written-records.md)). |
| The person's claims on one record past those checked (decide.md, reading 73) | F8.3, with the limits F3.4 and gate C measure ([E14-T05](../tickets/E14-T05-model-written-records.md)). |
| Received taint (decide.md, reading 18) | Recall writes the `received` taint event, at F8.3 and F9.1b ([E14-T05](../tickets/E14-T05-model-written-records.md) and [E15-T02](../../epic-15-recall-in-full/tickets/E15-T02-similarity-half.md)). |

## Consequence

Each of these is a reading F8 takes and records in `docs/decisions.md` under RULE-14-01. A new field on a kind, such as a session member, is a profile change, which is free only before gate D ([Epic 17](../../epic-17-freeze-and-hardening/README.md)).
