# E41-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E41-T05](E41-T05-pinned-module-case.md).

## Tasks

1. Check each RULE-41 condition against the ticket Results, and the disposition of each item in [finding 01](../findings/01-federation-review.md).
2. From a fresh checkout at the checked revision, run the vectors and the pinned-module case, and replay both revisions offline.
3. Review both claims, recording any overturn fact with its evidence, and remediation only after a recheck.
4. Hand off the contract, the admission rule, the reference, the vectors and the extended case.

## Acceptance criteria

- [ ] RULE-41-01 to RULE-41-05 have reproducible evidence.
- [ ] Both claims are cleared and the plan derives `epic-41-closure-ready`.

## Verification

```sh
P=development/epics/epic-41-external-ontologies/epic-41-external-ontologies.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-41-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-41-02-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence query explain epic-41-closure-ready "$P"
```

## Result

Outline. Acceptance checks have not run.
