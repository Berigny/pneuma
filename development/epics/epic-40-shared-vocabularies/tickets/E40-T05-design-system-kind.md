# E40-T05 · Add a design-system kind

## Summary

**Role** engineer. **Target** an additional kind for design-system patterns and their checked use. **Depends on** [E40-T04](E40-T04-requirement-query.md).

## Tasks

1. Open the additional kind in the synthetic setting through the existing category process. Give it a profile for component versions, guidance, rendered behaviour and the conditions for using a variant.
2. Use the shared requirement, release and upload-pattern references to extend the competency query. Check the old guidance using a versioned story, render or equivalent reproducible artifact.
3. Exercise the case with that evidence omitted. Propose a correction and then add a checked observation of corrected guidance in a later snapshot.

## Acceptance criteria

- [x] RULE-40-05. The kind opens at a valid address and uses eight nodes and its own O and X passes. It reuses the existing identities and typed links.
- [x] The query identifies the older pattern guidance as needing review while retaining the verified API result. Omitting the UI evidence yields unknown behaviour.
- [x] A proposed correction leaves Actualisation open. The checked observation establishes it for the observed version. Earlier addresses and profile references remain valid after the new kind opens.

## Verification

Run kind opening, checked stale guidance and missing-evidence cases. Record the kind address, profile version and checked artifacts.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-design-system-kind "$P"
HENCE_AGENT=engineer hence task complete design-system-kind "$P" --agent engineer
```

## Result

Completed on 2026-12-11.

The design-system kind is added to the Epic 40 spike. It reuses the same
requirement revision and links a pattern version to each snapshot via the
`snapshot_pattern` fact.

- Snapshot B: old optional guidance triggers `design_system_review_needed`.
- Snapshot C: corrected required guidance triggers `design_system_satisfied`.
- Snapshot D: omitted pattern evidence leaves the design-system status unknown.

The API results from [E40-T04](E40-T04-requirement-query.md) are retained.
The profile, fixture and finding are in
[03-kind-profiles.md](../findings/03-kind-profiles.md) and
[05-epic40-spike.md](../findings/05-epic40-spike.md).

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
python3 -B tools/spike_epic40_query.py
HENCE_AGENT=engineer hence task complete design-system-kind "$P" --agent engineer
```

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `0f87cbc`, the commit that recorded its Result; no CI job ran the spike there.

```record
trace = "ticket-walk/0"
subject = "task:design-system-kind"
context = "epic-40"
goal = "The design-system kind flags stale pattern guidance for review and leaves omitted evidence unknown."
commit = "0f87cbcd57fd9ff6f0a242b140b9820eb05059c5"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-05-kind-opens"
says = "The kind opens at a valid address and uses eight nodes and its own O and X passes. It reuses the existing identities and typed links."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "ce570c0020fd3575473cd09699aeb97a701f8a92b46954c31e357864ca3ef4a2" }, { path = "spikes/epic40-query.toml", sha256 = "62495474d54f2dc1c192e8449c035716609a097e621f3e0dcc9cf9f1d02f1bc4" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "9b5d2c9f7cbcc50113cf33157d4d6724acd834dd19f7536bff2590f16e918c94" }]
checks = [{ command = "hence query explain ready-design-system-kind \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }, { command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
captured = []

[[claim]]
id = "stale-guidance-flagged"
says = "The query identifies the older pattern guidance as needing review while retaining the verified API result. Omitting the UI evidence yields unknown behaviour."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "ce570c0020fd3575473cd09699aeb97a701f8a92b46954c31e357864ca3ef4a2" }, { path = "spikes/epic40-query.toml", sha256 = "62495474d54f2dc1c192e8449c035716609a097e621f3e0dcc9cf9f1d02f1bc4" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "9b5d2c9f7cbcc50113cf33157d4d6724acd834dd19f7536bff2590f16e918c94" }]
checks = [{ command = "hence query explain ready-design-system-kind \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }, { command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
captured = []

[[claim]]
id = "correction-and-addresses"
says = "A proposed correction leaves Actualisation open. The checked observation establishes it for the observed version. Earlier addresses and profile references remain valid after the new kind opens."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "ce570c0020fd3575473cd09699aeb97a701f8a92b46954c31e357864ca3ef4a2" }, { path = "spikes/epic40-query.toml", sha256 = "62495474d54f2dc1c192e8449c035716609a097e621f3e0dcc9cf9f1d02f1bc4" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "9b5d2c9f7cbcc50113cf33157d4d6724acd834dd19f7536bff2590f16e918c94" }]
checks = [{ command = "hence query explain ready-design-system-kind \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }, { command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
captured = []
```
