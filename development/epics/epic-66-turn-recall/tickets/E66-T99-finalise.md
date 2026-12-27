# E66-T99 · Review the chat comparison

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-66"
goal = "Owner request for a synthetic chat with selected prior context. Review the chat comparison."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-66-99"
says = "Verify the pinned comparison, read lifetime, parity, controls and disclosure limits. Report any gaps before further use."
artifacts = [
  { path = "development/epics/epic-66-turn-recall/tickets/E66-T01-chat.md" },
  { path = "development/tools/test_epic66_review.py" },
  { path = "development/epics/epic-66-turn-recall/findings/SYNTHESIS.md" },
  { path = "development/epics/epic-66-turn-recall/claim-register.yaml" },
  { path = "development/epics/epic-66-turn-recall/epic-66.contract.yaml" },
  { path = "development/epics/epic-66-turn-recall/findings/99-finalise.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic66_review.py -v", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-66-turn-recall/epic-66-turn-recall.spl", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E66-T01](E66-T01-chat.md). See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-66.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Challenge the separation of retrieved statements from instructions, the baseline and the treatment of conflicts. Check the manual run separately from offline CI.

## Acceptance criteria

- [ ] RULE-66-99. Verify the pinned comparison, read lifetime, parity, controls and disclosure limits. Report any gaps before further use.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-66-turn-recall/epic-66-turn-recall.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-66-turn-recall/epic-66-turn-recall.spl
```

## Result

The [review](../findings/99-finalise.md) checked all three named cases, both API runs and both local series. Keep the optimisation experimental. Repeated lookups improved more reliably than complete chats.
