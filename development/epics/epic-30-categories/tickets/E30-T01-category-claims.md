# E30-T01 · Add category claims and their tools

## Summary

**Role** engineer. **Target** `open_category`, `rename_category` and `retract_category`, with the budgets of design 8. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-category-claims`).

This work also requires [E46-T99](../../epic-46-category-experiments/tickets/E46-T99-finalise.md). Check `epic-46-handoff-accepted` in this plan.

## Tasks

1. Refine the scope with the owner: which of design 8's steps ship first, and whether design 12 item 10 changes any budget.
2. Add the three category tools to the MCP server, with the fields and `why_not` codes of design 8.
3. Write each proposal as a category claim that holds no records and claims no position while pending.
4. Hold the budgets: one proposal a day, three pending, two renames in 30 days, a 30-day cooldown after retraction and twelve categories beyond the modes.
5. Leave every outcome to the person, in the app.

## Acceptance criteria

- [ ] RULE-30-01 and RULE-30-03. `open_category`, `rename_category` and `retract_category` write category claims within the budgets, and the person picks every outcome.
- [ ] RULE-30-01. A refusal lists every reason that applies, and a model sees outcomes only through `places`.
- [ ] RULE-30-03. A case goes past each budget and is refused with `budget` or `cooldown`.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete category-claims development/epics/epic-30-categories/epic-30-categories.spl --agent engineer
```

## Notes

[Design 8, category tools](../../../../docs/design.md#category-tools) gives the fields, the refusal codes and the budgets. [Design 12 item 10](../../../../docs/design.md#still-to-decide) leaves what the twelve counts open.

The tools join the write tools of [E24-T03](../../epic-24-mcp-server/tickets/E24-T03-write-tools.md). The person decides in the app, as for the place changes of [E27-T02](../../epic-27-viewer/tickets/E27-T02-map-and-places.md).

## Result

Pending. Scope to refine before starting.
