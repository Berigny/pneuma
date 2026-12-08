# Finding 01 · Sync can fork claims made offline

- **Kind** Fact from the design's phase list and risks.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E38-T01, E38-T02, RULE-38-01 to RULE-38-03 and CLAIM-38-01.

## What was checked

- [Design 10, later phases](../../../../docs/design.md#later-phases): phase 5 sync with a merge rule.
- [Design 11](../../../../docs/design.md#11-risks): sync can fork claims made offline.
- [Design 9, what it decides](../../../../docs/design.md#what-it-decides): which place is in force.
- [auth.md, section 1](../../../../docs/auth.md#1-who-a-person-is): records keep their own access.

## What was found

| Part | What the documents say |
|---|---|
| Merge rule | Phase 5 brings sync with a merge rule for claims made on different machines. The rule itself is not stated. |
| Risk | Sync can fork claims made offline. |
| Place in force | The person outranks a model, a model the default, and each source's later claim its earlier one. Two machines offline can each hold a later claim. |
| Access | Control over each record stays with that evidence object's keys, not with session roles. |
| Accounts | auth.md names phase 5 sync as a hosted part that brings the account service. |

The documents do not state the merge rule, nor how an erasure on one machine reaches the other. Both are for the owner when the scope is refined.

## Consequence

E38-T01 states the merge rule as a rule set, with removal and shuffle cases, before any sync is built. E38-T02 syncs through the account service under it. [E38-T01](../tickets/E38-T01-merge-rule.md) · [E38-T02](../tickets/E38-T02-sync-service.md)
