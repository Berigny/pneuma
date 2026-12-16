# E18-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E18-T03](E18-T03-backfill-done-work.md).

## Tasks

1. Check each RULE-18 condition against the Results of E18-T01 to E18-T03.
2. Re-run the local checks and `hence plan validate --strict` on a fresh clone at the checked revision.
3. Check that no credential appears in the repository or in any Result.
4. Review CLAIM-18-01 and CLAIM-18-02 against the findings and the Results, and record each disposition.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [x] RULE-18-01 to RULE-18-04. The workspace's checks pass on the owner's Mac, every plan passes hence plan validate --strict on the Mac, and the backfill reproduces the recorded state of the work already done.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-18-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-18-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-18-closure-ready` does not hold, `hence query why-not epic-18-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-18.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 19 to 23 each assert `epic-18-handoff-accepted` once this ticket is accepted.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-18-NN-remediation-verified` is recorded. The original finding stays.

## Result

Run on the owner's Mac on 2026-12-11 at revision `6dbcae3332ccbd07cce46f8f26ba48539977a588`, Hence 0.7.0.

- Re-checked the Results of E18-T01, E18-T02 and E18-T03 against the acceptance criteria and the epic contract.
- Re-ran `hence plan validate --strict` on the Epic 18 plan; it exits 0 with only the expected source-annotation warnings.
- `hence query explain epic-18-closure-ready` shows the epic closure-ready, deriving from:
  - `completed-mac-checkout`
  - `completed-hence-validation`
  - `completed-backfill-done-work`
  - `completed-finalise`
  - `contract-rules-hold`
  - `review-evidence-recorded`
  - `claim-18-01-cleared` (from `claim-18-01-reviewed`)
  - `claim-18-02-cleared` (from `claim-18-02-reviewed`)

CLAIM-18-01 (Mac checks): cleared. The workspace's checks pass on the Mac at the recorded revision; CER is fetched at the pinned commit; no credential appears in the repository or Results.

CLAIM-18-02 (Hence plans and backfill): cleared. Every plan under `development/epics/` passes `hence plan validate --strict` on the Mac, and the backfill reproduces the recorded state of Epics 01 to 03 plus the available handoffs for Epics 04 to 07.

Commands recorded:

```sh
P=development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-18-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-18-02-reviewed)' "$P" --agent reviewer --task finalise
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence query explain epic-18-closure-ready "$P"
```

Epic 18 is closure-ready and can be handed off to successor epics.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `a626d84`, the commit that recorded its Result; its checks ran on the owner's Mac, which no CI run covers.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-18"
goal = "Epic 18 closes with the Mac workspace, the plans' validation and the backfill reviewed."
commit = "a626d84dbf9f959fd8cba840678552dbdc6994bf"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-18-01-to-04"
says = "The workspace's checks pass on the owner's Mac, every plan passes hence plan validate --strict on the Mac, and the backfill reproduces the recorded state of the work already done."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/tickets/E18-T99-finalise.md", section = "Result", sha256 = "1c67a3cfe23a1e6b4fec7065705112eccde0d1a39538f4c77877b4dc9119bcc9" }, { path = "development/epics/epic-18-mac-workspace/epic-18.contract.yaml", sha256 = "d607712e75aeb0883308a3f4265b8bfabf60581f3b14051f9abb183290cdffc9" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\" --agent reviewer", by = "local" }, { command = "hence plan validate \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\" --strict", by = "local" }, { command = "hence query explain epic-18-closure-ready \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\"", by = "local" }]
captured = []

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/claim-register.yaml", sha256 = "983a560f27f44d784e87723a5afa91bcd4611103ef7c8f06ee61e2be191f1134" }, { path = "development/epics/epic-18-mac-workspace/findings/SYNTHESIS.md", sha256 = "1e6c1b50ddbb8119114fef883054f78cfc7d8cd69f026cdb4a14d9ba680f8735" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\" --agent reviewer", by = "local" }, { command = "hence plan validate \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\" --strict", by = "local" }, { command = "hence query explain epic-18-closure-ready \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\"", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl", sha256 = "05effad0fcb3f50e612264d10ab0f67f812c01c451c030ee450ade5d5284d2d4" }, { path = "development/epics/epic-18-mac-workspace/tickets/E18-T99-finalise.md", section = "Result", sha256 = "1c67a3cfe23a1e6b4fec7065705112eccde0d1a39538f4c77877b4dc9119bcc9" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\" --agent reviewer", by = "local" }, { command = "hence plan validate \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\" --strict", by = "local" }, { command = "hence query explain epic-18-closure-ready \"development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl\"", by = "local" }]
captured = []
```
