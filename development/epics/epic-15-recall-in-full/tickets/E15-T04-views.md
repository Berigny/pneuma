# E15-T04 · F9.3 Views: lineage, history, places and session

## Summary

**Role** engineer. **Target** `lineage`, `history`, `places` and `session` in `pneuma-recall`, and `spikes/vectors/recall/views.json`. **Depends on** [E15-T01](E15-T01-exact-half.md) and [E14-T99](../../epic-14-capture-and-verified-use/tickets/E14-T99-finalise.md).

## Tasks

1. Build `lineage(record)`: the events that name the record, each with its run stamp and the why and why-not recomputed from its rule run.
2. Build `history(record)`: its grade, place and links at each seq where one changed, each with the event that changed it.
3. Build `places(scope)`: the open categories with codes as decimal strings and the number of records placed at each in the caller's scope, never unmet or uncovered counts.
4. Build `session(id)`: the session's records in log order with grades and places.
5. Return the refusals `out-of-scope` and `unknown-record` as values. Return ids, codes, grades, places and `why` tokens only, never record text.
6. Write the view vectors, and record question 27's default or the owner's choice.
7. Show each `not-captured` gap ([E14-T07](../../epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md)) in `session(id)` and `lineage` at its place in log order, with its cause, and a session's parent as reported ([E14-T06](../../epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md)).

## Acceptance criteria

- [ ] RULE-15-06. The view vectors pass, and codes are decimal strings in every view.
- [ ] RULE-15-06. No view writes a use fact or returns record text.
- [ ] MVP (b): `lineage` shows `supersede-chain`'s supersessions beside their targets, with whether each stands and its rule ids.
- [ ] RULE-15-01. Zero unexplained mutants, CI is green, and question 27's default is recorded in `docs/decisions.md`.
- [ ] RULE-15-06. `session` and `lineage` show gaps with their causes and a session's reported parent, and a gap is never shown as an abstention.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-recall
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-recall
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete views development/epics/epic-15-recall-in-full/epic-15-recall-in-full.spl --agent engineer`.

## Notes

Step F9.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9), "Views", and "Views" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify).

F9.3 needs F9.1a and F8.3 ([E14-T05](../../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)). Handoffs are whole-epic, so the plan waits for E14-T99.

Question 27 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner) is an open item of this epic ([finding 02](../findings/02-open-questions.md)).

The MCP server that exposes the views waits ([foundation 11](../../../../docs/foundation.md#11-deferred), and [Epic 24](../../epic-24-mcp-server/README.md)). The recount half of MVP (b) is F10.2 ([E16-T02](../../epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md)).

## Result

Pending. Ticket verification not run.
