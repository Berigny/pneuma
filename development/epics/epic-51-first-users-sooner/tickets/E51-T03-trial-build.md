# E51-T03 · Build the thin trial

## Record

```record
trace = "ticket-walk/0"
subject = "task:trial-build"
context = "epic-51"
goal = "E51-T01's decision. Build the thin trial."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-51-03"
says = "A local build of hook capture, the vault, MCP recall and `brief://` over stdio, and a minimal record view installs, uninstalls and erases on a clean Mac, passes the `no-network` job, and is the exact revision the trial uses."
artifacts = [
  { path = "development/epics/epic-51-first-users-sooner/findings/01-trial-build.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E51-T01](E51-T01-trial-decision.md), [E51-T02](E51-T02-plain-cues.md), E09-T99 accepted.

**Origin** E51-T01's decision. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Assemble only what the decision includes, from accepted crates.
2. Script install, uninstall and erase on a clean Mac.
3. Record the revision and its checks.

## Acceptance criteria

- [ ] RULE-51-03. A local build of hook capture, the vault, MCP recall and `brief://` over stdio, and a minimal record view installs, uninstalls and erases on a clean Mac, passes the `no-network` job, and is the exact revision the trial uses.

## Verification

```sh
hence query explain ready-trial-build development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
