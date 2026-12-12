# ENN-TNN · Title

> **Using this template.** Copy it to `development/epics/epic-NN-*/tickets/ENN-TNN-<task>.md`, where `<task>` is the plan's task name. Replace every placeholder and delete this note. The record block opens with the ticket ([ticket records](ticket-records.md), AGENTS.md "Tickets"): claims start unpinned, so the ticket is unknown until it closes.

## Summary

**Role** engineer. **Target** what this ticket delivers. **Depends on** the tickets or entry facts it needs.

## Tasks

1. ...

## Acceptance criteria

- [ ] RULE-NN-NN. ...

## Verification

```sh
HENCE_AGENT=engineer hence task complete <task> development/epics/epic-NN-*/epic-NN-*.spl --agent engineer
```

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:<task>"
context = "epic-NN"
goal = "One line: what is true when this ticket is done."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-nn-nn"
says = "The first acceptance criterion, as a claim."
artifacts = [{ path = "path/to/file" }, { path = "docs/contracts/name.md", section = "Heading text" }]
checks = [{ command = "the command run by hand", by = "local" }]
captured = []
```
