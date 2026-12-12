# E40-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** independent verification and disposition of both claims. **Depends on** [E40-T07](E40-T07-profile-data.md), [E40-T08](E40-T08-missing-entry.md) and [E40-T09](E40-T09-open-design-kind.md), which carry [finding 06](../findings/06-handoff-readiness.md)'s steps to close.

## Tasks

1. Check RULE-40-01 through RULE-40-06 against the ticket Results and linked artifacts.
2. From a fresh checkout at the checked revision, exercise the requirement-change question, adding the design-system kind, the wrong-version and missing-evidence cases, offline replay and the placement query.
3. Review both claims and record any overturn facts with their evidence. Record remediation only after rerunning the relevant check.
4. Dispose of items V01 to V03 of [Epic 41 finding 01](../../epic-41-external-ontologies/findings/01-federation-review.md#items-for-epic-40s-review): whether any external term affects a conclusion and is pinned, one direction convention in the mapping register, and the open `swo:is-version-of?` line.
5. Hand off the profiles, mapping register, entity and relation contract, synthetic case, query output, verified exports and ticket Results.

## Acceptance criteria

- [ ] Each contract rule has reproducible evidence at the checked revision.
- [ ] The reviewer independently reproduces the baseline and revised results and their derivations offline.
- [ ] Both claims are cleared and the Hence plan derives `epic-40-closure-ready`.

## Verification

From the repository root, record the Hence version and the checked revision.
Use these commands once the corresponding review checks have evidence.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence --version
hence query explain ready-finalise "$P"
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-40-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-40-02-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-40-closure-ready "$P"
```

On failure, use `hence query why-not epic-40-closure-ready "$P"`. The
[claim register](../claim-register.yaml) and SPL name the failure and
remediation facts. Preserve the original finding with the recheck.

## Result

Outline. Acceptance checks have not run. A pre-review on 2026-12-12 ([finding 06](../findings/06-handoff-readiness.md)) found RULE-40-05 not met and RULE-40-02 and RULE-40-04 partial. The mapping register items V01 to V03 are corrected in [finding 03](../findings/03-kind-profiles.md).
