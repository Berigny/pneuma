# E69-T02 · Check explicit corrections before release

## Record

```record
trace = "ticket-walk/0"
subject = "task:changes"
context = "epic-69"
goal = "Owner request of 2026-12-27. Check explicit corrections before release."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-02"
says = "Evaluate a chain of live reports with explicit replacements, disagreements, denials and ambiguity beyond the shortlist. Test both orderings, repeats, misbound corrections and missing links. Release only the checked winner."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/02-changes.md" },
  { path = "spikes/blind-recall/subject-trials.md" },
  { path = "spikes/blind-recall/live_chain.py" },
  { path = "spikes/blind-recall/test_live_chain.py" }
]
checks = []
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/02-changes.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [ ] RULE-69-02. Evaluate a chain of live reports with explicit replacements, disagreements, denials and ambiguity beyond the shortlist. Test both orderings, repeats, misbound corrections and missing links. Release only the checked winner.

## Verification

```sh
hence query explain ready-changes development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_live_chain.py' -v
```

## Result

No measurements recorded yet.
