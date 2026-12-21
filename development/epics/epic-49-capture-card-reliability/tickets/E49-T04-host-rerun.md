# E49-T04 · Rerun the restatement eval in each host

## Record

```record
trace = "ticket-walk/0"
subject = "task:host-rerun"
context = "epic-49"
goal = "E19-T04's procedure. Rerun the restatement eval in each host."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-04"
says = "The 60-turn eval runs again in headless Claude Code and in Claude Desktop with the folding probe, and each host's rate and lower bound are recorded against 95%, with every miss classified."
artifacts = [
  { path = "development/epics/epic-49-capture-card-reliability/findings/01-rerun.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E49-T02](E49-T02-fold-repeats.md), [E49-T03](E49-T03-post-turn-check.md).

**Origin** E19-T04's procedure. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Rerun headless Claude Code with `drive.py`.
2. With the owner, rerun Claude Desktop after restarting it on the fixed probe.
3. Record both in E19-T04's table form.

## Acceptance criteria

- [ ] RULE-49-04. The 60-turn eval runs again in headless Claude Code and in Claude Desktop with the folding probe, and each host's rate and lower bound are recorded against 95%, with every miss classified.

## Verification

```sh
hence query explain ready-host-rerun development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -I spikes/clients/card/compare.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
