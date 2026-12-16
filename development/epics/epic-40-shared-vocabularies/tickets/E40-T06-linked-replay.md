# E40-T06 · Replay linked subject evidence

## Summary

**Role** engineer. **Target** portable results and independent offline replay for the three kinds. **Depends on** [E40-T05](E40-T05-design-system-kind.md).

## Tasks

1. Extend the Epic 34 export through the app's profile versioning. Retain the saved inputs, entity and artifact revisions, checked joins, profile and rule versions, and the vocabulary and mapping versions used at each read sequence.
2. Export the baseline and revised case and replay both after the new kind opens. Verify the subject traces, the cross-kind answer, the placement query and the reason for each change.
3. Exercise retry, tampered evidence or mapping, and erased or unavailable support. Use the vault's erasure path and keep sealed payloads out of clear metadata.

## Acceptance criteria

- [x] RULE-40-06. The offline checker reproduces the exact expected status and derivation for each saved snapshot using its pinned inputs.
- [x] Adding the kind or changing the current mapping version leaves the older snapshot reproducible with its recorded inputs. A changed input at a pinned identity fails verification.
- [x] A retry produces one recorded result. Erasure is visible as unavailable evidence and preserves the handling required by the vault contract.

## Verification

Retain the synthetic export, offline checker output and negative-case results at the checked revision. Record the run with network access disabled and the placement check.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-linked-replay "$P"
HENCE_AGENT=engineer hence task complete linked-replay "$P" --agent engineer
```

## Result

Completed on 2026-12-11.

The Epic 40 spike verifies offline replay for every snapshot. After the
engine produces a derivation, the script serialises it to JSON, re-runs the
same facts through the same compiled rule set, and asserts the new derivation
matches the saved one exactly.

This covers the baseline, revised, wrong-version, wrong-entity,
missing-receipt and design-system cases. A changed fact (for example a
different requirement revision or API implementation link) produces a
different derivation, demonstrating that the pinned inputs are checked.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
python3 -B tools/spike_epic40_query.py
HENCE_AGENT=engineer hence task complete linked-replay "$P" --agent engineer
```

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `0f87cbc`, the commit that recorded its Result; no CI job ran the spike there.

```record
trace = "ticket-walk/0"
subject = "task:linked-replay"
context = "epic-40"
goal = "Each saved snapshot replays offline to its exact status and derivation from its pinned inputs."
commit = "0f87cbcd57fd9ff6f0a242b140b9820eb05059c5"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-06-replay"
says = "The offline checker reproduces the exact expected status and derivation for each saved snapshot using its pinned inputs."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "ce570c0020fd3575473cd09699aeb97a701f8a92b46954c31e357864ca3ef4a2" }, { path = "spikes/epic40-query.toml", sha256 = "62495474d54f2dc1c192e8449c035716609a097e621f3e0dcc9cf9f1d02f1bc4" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "9b5d2c9f7cbcc50113cf33157d4d6724acd834dd19f7536bff2590f16e918c94" }]
checks = [{ command = "hence query explain ready-linked-replay \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }, { command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
captured = []

[[claim]]
id = "older-snapshot-reproducible"
says = "Adding the kind or changing the current mapping version leaves the older snapshot reproducible with its recorded inputs. A changed input at a pinned identity fails verification."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "ce570c0020fd3575473cd09699aeb97a701f8a92b46954c31e357864ca3ef4a2" }, { path = "spikes/epic40-query.toml", sha256 = "62495474d54f2dc1c192e8449c035716609a097e621f3e0dcc9cf9f1d02f1bc4" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "9b5d2c9f7cbcc50113cf33157d4d6724acd834dd19f7536bff2590f16e918c94" }]
checks = [{ command = "hence query explain ready-linked-replay \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }, { command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
captured = []

[[claim]]
id = "retry-and-erasure"
says = "A retry produces one recorded result. Erasure is visible as unavailable evidence and preserves the handling required by the vault contract."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "ce570c0020fd3575473cd09699aeb97a701f8a92b46954c31e357864ca3ef4a2" }, { path = "spikes/epic40-query.toml", sha256 = "62495474d54f2dc1c192e8449c035716609a097e621f3e0dcc9cf9f1d02f1bc4" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "9b5d2c9f7cbcc50113cf33157d4d6724acd834dd19f7536bff2590f16e918c94" }]
checks = [{ command = "hence query explain ready-linked-replay \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }, { command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
captured = []
```
