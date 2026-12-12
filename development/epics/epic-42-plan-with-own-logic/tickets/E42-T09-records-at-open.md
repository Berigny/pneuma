# E42-T09 · Start a ticket's record when it opens

## Summary

**Role** reviewer. **Target** an AGENTS.md rule that every new ticket opens with its record and closes by pinning it. **Depends on** [E42-T02](E42-T02-ticket-records.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. Add the rule to AGENTS.md: a new ticket opens with a record holding its origin, goal and one claim per acceptance criterion, unpinned, so that it is unknown. Closing it means pinning at the commit and citing the CI run once it passes. No status is written by hand.
2. Old code with no record gets a record when a ticket next changes it.
3. Add the rule to the ticket template and to [INITIATION.md](../../../INITIATION.md).

## Acceptance criteria

- [x] AGENTS.md, the ticket template and INITIATION.md state the rule.
- [x] `cargo run -p pneuma-scan -- leak` reports nothing.

## Verification

```sh
cargo run -p pneuma-scan -- leak
HENCE_AGENT=reviewer hence task complete records-at-open development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent reviewer
```

## Result

Completed on 2026-12-12, on `0808b92` with the changes uncommitted.

- AGENTS.md has a new "Tickets" section: a ticket opens with an unpinned record and closes on a passing CI run, pinned at its commit with the run cited. Checks run by hand support nothing. Code with no record gets one when next changed.
- [development/ticket-template.md](../../../ticket-template.md) is the ticket template, with the record block. [INITIATION.md](../../../INITIATION.md) states the rule.
- `cargo run -p pneuma-scan -- leak`: no findings.


## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:records-at-open"
context = "epic-42"
goal = "Every ticket opens with its record and closes by pinning it at a passing CI run."
commit = "ca3765ea16ccbf1be4510662c0031ac48f06a2bc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-stated"
says = "AGENTS.md, the ticket template and INITIATION.md state the rule."
artifacts = [{ path = "AGENTS.md", section = "Tickets", sha256 = "2ded9bc6c2d003b17af8f8c61d9a8a355c90dd6fea117647f96e741da2fdc351" }, { path = "development/ticket-template.md", sha256 = "dde98ba090201a9ea3da43f75f29125989c4911493d24f97800307de61aaf8f2" }, { path = "development/INITIATION.md", sha256 = "3cb84f2fcc6f60fbcff774383dfdf21340f7b21fae104b71932a0cd1cc69051d" }]
```
