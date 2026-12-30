# E82-T01 · Installer packaging, signing and notarization

## Record

```record
trace = "ticket-walk/0"
subject = "task:packaging"
context = "epic-82"
goal = "Owner request of 2026-12-29. A person installs the local app on a fresh Mac or Windows machine without a terminal and trusts the release."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-73-01"
says = "A signed, notarized installer exists for Mac and a signed installer for Windows, and a fresh machine trusts the release identity or records exactly why it does not."
artifacts = [
  { path = "development/epics/epic-82-onboarding-setup/epic-82.contract.yaml" },
  { path = "development/epics/epic-82-onboarding-setup/findings/SYNTHESIS.md" }
]
checks = [{ command = "Not run: production packaging waits for the Epic 23 app binary and the owner's signing identity", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** signed, notarized Mac installer and signed Windows installer for the local app. **Depends on** the Epic 23 app binary and the owner's signing identity for production; the spike can investigate packaging without them.

## Tasks

1. Reuse `spikes/mcp-thin/install.ps1`'s restricted install directory and `active.sha256` build selection as the packaging baseline.
2. Produce a signed, notarized Mac installer and a signed Windows installer, each with licence notices.
3. Record the fresh-machine trust check on both platforms, including SmartScreen behaviour on Windows.
4. Record every exclusion; a test certificate does not establish distribution trust (E22-T02).

## Acceptance criteria

- [ ] RULE-82-01. A signed, notarized installer exists for Mac and a signed installer for Windows, and a fresh machine trusts the release identity or records exactly why it does not.

## Verification

```sh
HENCE_AGENT=engineer hence task complete packaging development/epics/epic-82-onboarding-setup/epic-82-onboarding-setup.spl --agent engineer
```

## Result

Not started. The signing identity and the update channel are the owner's decisions, recorded as open items in the epic contract.
