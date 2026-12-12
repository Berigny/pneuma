# Finding 06 · Epic 40 is a checked design and spike, not yet ready to hand off

- **Kind** Pre-review of E40-T99 against RULE-40-01 to RULE-40-06, made while fitting Epic 40 to Epic 41. It is not the reviewer's acceptance.
- **Checked** 2026-12-12, pneuma at `0f87cbc` with the day's uncommitted changes: the revised spike, and the mapping register corrections in [finding 03](03-kind-profiles.md).
- **Bears on** E40-T99, CLAIM-40-01, CLAIM-40-02, and [E41-T05](../../epic-41-external-ontologies/tickets/E41-T05-pinned-module-case.md), which waits on `epic-40-handoff-accepted`.

## What changed today to fit Epic 41

- **Test results are admitted reports.** `tools/spike_epic40_query.py` now takes the software kind's test results from CI-captured test-run reports, admitted under the [ontology contract](../../../../docs/contracts/ontology.md) §4. A new `pasted-tests` snapshot shows that a pasted report supports nothing. The first seven snapshots give the same results as before.
- **Replay checks its inputs.** Each snapshot's inputs are pinned by hash. Replay finds a changed inventory fact or report (`altered-input`) and reports an erased report as unavailable (`unavailable`), before any rule runs.
- **Mapping register.** Direction words are now read from the local term. The open `swo:is-version-of?` line is now "reference only". The register says that no external term affects a conclusion and that its term ids are not checked against the sources (Epic 41 finding 01, V01 to V03).

## Rule by rule

| Rule | State | Evidence or gap |
|---|---|---|
| RULE-40-01 | Holds | [The fixture](../fixtures/reporting-case.md) pins the case, its baseline and revision, scope and expected outcomes. |
| RULE-40-02 | Partly | The profiles have eight nodes, O and X questions, defaults and exceptions, but only as Markdown in finding 03. They are not versioned data that a run reads. No external term affects a conclusion, so the pinning clause holds only because nothing needs pinning. |
| RULE-40-03 | Holds in the spike | Durable keys, the wrong-entity and wrong-version controls, and typed relations ([finding 04](04-entity-and-relation-contract.md)). |
| RULE-40-04 | Partly | The query answers from checked support. Snapshot D gives no design-system conclusion, which the docs call "unknown". That matches the contract's status rules, but the spike records no missing entry naming the declared inventory and read sequence. |
| RULE-40-05 | Not met | The design-system kind has the placeholder address `kind:design-system/0`, not a kind opened through the kind process. That process is [E34-T01](../../epic-34-kinds/tickets/E34-T01-kinds-dictionaries.md), still Outline and waiting on Epic 30. |
| RULE-40-06 | Holds in the spike (since today) | The replay, altered-input and erasure checks above. These use in-memory bundles, not the vault's export and erasure, which Epic 34's E34-T05 and Epics 07 and 08 provide. |

## Entry

The plan's entry rule says to accept E34-T99 and record `epic-34-handoff-accepted` before E40-T02 starts. That fact was recorded in `f4f2cbf`, but E34-T99 is still Pending and Epic 34 has built nothing in code ([Epic 34 finding 03](../../epic-34-kinds/findings/03-ontology-integration.md)). Every Epic 40 result therefore rests on the Python reference engine and placeholder kinds, not on Epic 34's subject walk.

## Consequence

E40-T99 cannot honestly clear RULE-40-05, and RULE-40-02 and RULE-40-04 are partial. `epic-40-handoff-accepted` should not be recorded yet, so [E41-T05](../../epic-41-external-ontologies/tickets/E41-T05-pinned-module-case.md) stays blocked. The rest of Epic 41 (T01 to T04) does not depend on it.

To close Epic 40:
1. Build Epic 34's kinds (E34-T01) and subject walk (E34-T04 to E34-T06).
2. Turn the profiles into versioned data that a run reads.
3. Record a missing entry for snapshot D.
4. Have the reviewer run E40-T99 from a fresh checkout.

Whether to leave the early `epic-34-handoff-accepted` in the plan with a note, or to reopen the plan, is the owner's call.
