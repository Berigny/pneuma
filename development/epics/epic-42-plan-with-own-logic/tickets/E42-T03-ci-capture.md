# E42-T03 · Admit check results captured by CI

## Summary

**Role** engineer. **Target** a CI job that runs each record's checks and writes a captured report the record can cite, so that `check_captured` can hold. **Depends on** [E42-T02](E42-T02-ticket-records.md).

[Finding 01](../findings/01-self-application.md).

## Tasks

1. Add a CI step that, for each record, runs its checks at the commit and writes a report: command, exit status, the commit, the hashes of the pinned artifacts and the hash of the output, under the [ontology contract](../../../../docs/contracts/ontology.md) §4's `test-run` kind.
2. Decide where captured reports live so that a model cannot write them: a CI artifact cited by run id and hash, checked by plain code. Put the choice to the owner if it needs a new store.
3. Assert `check_captured(c)` only when a captured report on the same artifact hashes passed, and make an earlier report that disagrees overturn it.

## Acceptance criteria

- [ ] RULE-42-04. A claim is strictly established only with a captured CI report on its pinned artifacts.
- [ ] A typed or pasted report gives no `check_captured` fact.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete ci-capture development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Not started.
