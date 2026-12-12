# E42-T07 · Pin records to a commit and a section

## Summary

**Role** engineer. **Target** records that pin artifacts as they were at a named commit, and pin one section of a Markdown file instead of the whole file. **Depends on** [E42-T02](E42-T02-ticket-records.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. Add `commit` to the record: when present, pinned hashes are read from `git show COMMIT:PATH`, so the record is a snapshot of that commit.
2. Add `section` to an artifact: the text from a Markdown heading to the next heading of the same or higher level. Its hash pins that section only.
3. Derive two statuses: **as of** the commit, which the plan's `completed-TASK` is compared with, and **now**, where a pinned artifact or section that has changed since overturns the claim. A change since is a notice, never a failure: the earlier snapshot keeps its statuses.
4. `--pin --at REV` pins from a commit and writes it into the record. Re-pin the six existing records at the commit that holds them.

## Acceptance criteria

- [x] RULE-42-03. A snapshot's as-of status depends only on the commit it names; a later edit elsewhere in a pinned file does not touch a section pin.
- [x] A change since the commit is reported with the artifact and section, and `--strict` does not fail on it.

## Verification

```sh
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete commit-section-pins development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0808b92` with the changes uncommitted.

- A record's `commit` makes it a snapshot. Pins are read with `git show`, and its as-of status is compared with the plan. Its status now is a notice naming each changed artifact or section, never a failure.
- An artifact's `section` pins one Markdown heading's text, outside fenced code. The heading must occur once.
- `--at REV --pin` writes the commit and its hashes.
- E41-T01 to T04 and E42-T01 and T02 are re-pinned at `0808b92`. The busy files they pinned whole (`docs/decisions.md`, design §9 and the subject walk contract) are now pinned by section.
- `test_plan_walk.py` has 10 snapshot tests against a throwaway git repository, so CI's shallow checkout needs no history.


## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:commit-section-pins"
context = "epic-42"
goal = "A record's as-of status depends only on its commit, and a section pin ignores edits elsewhere."
commit = "ca3765ea16ccbf1be4510662c0031ac48f06a2bc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-03-snapshot"
says = "A snapshot's as-of status depends only on its commit; a section pin ignores edits elsewhere in its file."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "60af4105ce4dfa47d0b41af2d7d3631edb241d39cc30dd6d47d5b4cf7461755a" }, { path = "development/tools/test_plan_walk.py", sha256 = "12e4e7eae558c7c646a95a715a340a0acaf1f97a47b250c7d0edc1b8c2f1aeba" }]
captured = [{ run = "48930349112", job = "vectors" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_*.py", by = "local" }]

[[claim]]
id = "change-is-a-notice"
says = "A change since the commit is reported with its artifact and section and does not fail --strict."
artifacts = [{ path = "development/ticket-records.md", section = "3. Rules and statuses", sha256 = "1ef6871c47e2b1bc63c28da22c3e66c01f8df85012b489f417092b2b5e846479" }]
```
