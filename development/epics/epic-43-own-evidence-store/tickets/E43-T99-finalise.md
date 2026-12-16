# E43-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E43-T01](E43-T01-copy-crates.md) and [E43-T02](E43-T02-retire-cer.md).

## Tasks

1. Check each RULE-43 condition against the Results of E43-T01 and E43-T02 and their CI runs.
2. Compare the copy with CER at `015d60cd`: each file of the four crates, with the names renamed, differs only as RULE-43-01 allows, and `evidence/` matches `SHA256SUMS`.
3. Check that no vector or scenario changed between the last commit with CER's crates and the checked revision.
4. Review CLAIM-43-01 and CLAIM-43-02 against the finding and the Results, and record each disposition, with the owner's choices from finding 01.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-43-01 to RULE-43-05. The store is the app's own, its formats keep their bytes, and nothing reads CER's repository.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

From the repository root:

```sh
P=development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-43-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-43-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-43-closure-ready` does not hold, `hence query why-not epic-43-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-43.contract.yaml) lists the rules and the open items.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-43-NN-remediation-verified` is recorded. The original finding stays.

## Result

Pending. Ticket verification not run.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-43"
goal = "Epic 43 closes with the store the app's own, its formats' bytes kept and nothing reading CER's repository, reviewed against the contract and the claims."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-01-to-05"
says = "The store is the app's own, its formats keep their bytes, and nothing reads CER's repository."
artifacts = [{ path = "development/epics/epic-43-own-evidence-store/tickets/E43-T99-finalise.md", section = "Result" },
             { path = "development/epics/epic-43-own-evidence-store/epic-43.contract.yaml" }]
checks = [{ command = "hence plan validate development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --strict", by = "local" }]
captured = []

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-43-own-evidence-store/claim-register.yaml" },
             { path = "development/epics/epic-43-own-evidence-store/findings/SYNTHESIS.md" }]
checks = [{ command = "hence query explain epic-43-closure-ready development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl" },
             { path = "development/epics/epic-43-own-evidence-store/tickets/E43-T99-finalise.md", section = "Result" }]
checks = [{ command = "hence plan validate development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --strict", by = "local" }]
captured = []
```
