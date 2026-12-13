# E33-T02 · Recalibrate decay and counting by replay

## Summary

**Role** engineer. **Target** the decay windows and counting checks, set by replay as a new rule version. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-decay-recalibration`).

## Tasks

1. Agree with the owner how chats are collected under a rule version with the longest candidate setting, and where they are kept.
2. Replay periods of 1, 4 and 7 days with 2, 3 and 4 fade ticks, and keep the shortest setting under which at least 95% of the records later replies cite were still in recall.
3. Replay the counting checks: the share of records at each grade at write, after one period and after 30 days, for first, middle and last turns.
4. Write the result as a new version of the decay set, and let the idle pass re-run under it within its budgets.
5. From the same chats, the person labels at least 200 pairs of a reply and a record it was returned: reused verbatim, cited by id, paraphrased or not used. Record the shares. If paraphrase is more than half of the reuse, record a design question for a plain-code reuse check ([proposed growth](../../../../docs/proposed-growth.md), section 2).

## Acceptance criteria

- [ ] RULE-33-02. On chats collected under a rule version with the longest candidate setting, replay sets the decay windows and counting checks as a new rule version.
- [ ] RULE-33-02. Old events stay valid under their own version, and the verifier replays both.
- [ ] RULE-33-02. The verbatim, id, paraphrase and unused shares of at least 200 labelled pairs are recorded, and a paraphrase share above half is recorded as a design question.
- [ ] No real chat or record text is committed: only counts, settings and the new rule version.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete decay-recalibration development/epics/epic-33-links-hints-and-recalibration/epic-33-links-hints-and-recalibration.spl --agent engineer
```

## Notes

[Design 12](../../../../docs/design.md#still-to-decide), items 1 and 2, give the replay. [Foundation 11](../../../../docs/foundation.md#11-deferred) leaves the windows as parameters, replayed through the verifier.

The decay set is in [E05-T06](../../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md), and the verifier in [E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md).

[AGENTS.md](../../../../AGENTS.md#data) allows only synthetic data in tests and forbids committing real conversations.

## Result

Pending. Scope to refine before starting.
