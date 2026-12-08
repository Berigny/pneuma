# E21-T04 · Record the model and limits decision

## Summary

**Role** reviewer. **Target** the owner's choice of model, floor, step and quote limits in `docs/decisions.md`, as a setting or a new rule version. **Depends on** [E21-T03](E21-T03-floor-and-step.md).

## Tasks

1. Put the measures of E21-T01, the labels of E21-T02 and the proposal of E21-T03 to the owner.
2. Record the owner's choice of model and form (8-bit or 32-bit), the floor and the step in `docs/decisions.md`, as a setting.
3. Record the 12-word limit and the three-record skip, kept or changed. A change is a new version of the evidence set.
4. Assert `model-choice-approved` once the entry is in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-21-04. The decision is recorded with its evidence.
- [ ] RULE-21-04. A changed limit names its new evidence-set version, and a changed floor or step names its setting.

## Verification

On the owner's Mac, from the repository root, once the owner's entry is in `docs/decisions.md`:

```sh
P=development/epics/epic-21-model-and-quote-limits/epic-21-model-and-quote-limits.spl
git log -1 --format=%H -- docs/decisions.md
hence task assert '(given model-choice-approved)' "$P" --agent reviewer --task model-and-limits-record
HENCE_AGENT=reviewer hence task complete model-and-limits-record "$P" --agent reviewer
```

Record the commit of the entry in the Result.

## Notes

[decisions.md, 2026-12-05](../../../../docs/decisions.md#2026-12-05), D6: the similarity model is chosen in the phase 0 spike, and similarity is never evidence.

[Epic 28](../../epic-28-similarity-runtime/README.md) runs the chosen model with the floor and step recorded here.

## Result

Pending. Ticket verification not run.
