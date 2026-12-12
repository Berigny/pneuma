# E34-T05 · Seal and replay subject evidence

## Summary

**Role** engineer. **Target** a versioned portable evidence record and offline verification for subject walks. **Depends on** [E34-T04](E34-T04-subject-rules.md).

## Tasks

1. Choose and record the schema version under the `pneuma-profile` contract. Add the proposal and trace formats with evidence references, statuses, saved inputs, links to prior traces and run versions. Each assertion carries its subject key, context, coordinate and conflict key, as E34-T08's reference does.
2. Use the profile, ingester, export and verifier conventions to seal and replay each trace. Key retries by the saved input, versions and read sequence.
3. Include the new records and derived views in erasure and report unavailable inputs during verification.

## Acceptance criteria

- [ ] RULE-34-04. Both the original and revised trace replay offline from an export using recorded inputs and versions.
- [ ] Repeating a write produces the same result without a duplicate event. A changed proof or fact reference fails verification.
- [ ] Sensitive source text stays sealed, and verification reports erased inputs as unavailable.
- [ ] A restored trace, where a later snapshot removes the defeater, replays with links to both earlier traces. A revised coordinate claim replays without changing the status of the claim it locates.

## Verification

Record the revision, checks, export and verification evidence in the Result.

```sh
HENCE_AGENT=engineer hence task complete subject-replay development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Result

Planned. Implementation verification has not run.
