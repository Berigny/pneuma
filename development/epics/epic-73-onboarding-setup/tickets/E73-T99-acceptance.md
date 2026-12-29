# E73-T99 · Fresh-machine onboarding acceptance

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-73"
goal = "Owner request of 2026-12-29. Scripted fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill, feeding Epic 29."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-99"
says = "Scripted fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill; every exclusion is recorded."
artifacts = [
  { path = "development/epics/epic-73-onboarding-setup/epic-73.contract.yaml" },
  { path = "development/epics/epic-73-onboarding-setup/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run: waits for E73-T01 to E73-T07 and a Windows VM", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the scripted fresh-machine acceptance drill that feeds Epic 29. **Depends on** E73-T01 to E73-T07.

## Tasks

1. On a fresh Mac and a fresh Windows VM, run the complete onboarding from install to first captured turn without opening a terminal.
2. Prove no network connection occurs except to an opted-in inference provider.
3. Run the restore-from-recovery-key drill into an empty key store and open every surviving record.
4. Record each exclusion and its authority; review the epic contract, claim register and each ticket's evidence.

## Acceptance criteria

- [ ] RULE-73-99. Scripted fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill; every exclusion is recorded.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-73-onboarding-setup/epic-73-onboarding-setup.spl --agent reviewer
```

## Result

Not started. A Windows VM, the distribution signing identity and the production app binary are outstanding.
