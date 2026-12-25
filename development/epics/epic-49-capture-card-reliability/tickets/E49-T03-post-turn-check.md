# E49-T03 · Check after each turn that one capture landed

## Record

```record
trace = "ticket-walk/0"
subject = "task:post-turn-check"
context = "epic-49"
goal = "Second audit section 3.1, item 3. Check after each turn that one capture landed."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-03"
says = "In hosts with a post-turn hook, one check per turn finds a turn with no capture and records it as missed, or writes the displayed answer if the decision allows, never twice. Hosts without such a hook are listed as uncovered."
artifacts = [
  { path = "spikes/clients/card/compare.py" },
  { path = "spikes/clients/card/probe.py" },
  { path = "spikes/clients/card/README.md" },
  { path = "spikes/clients/card/test_card.py" }
]
checks = [
  { command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E49-T01](E49-T01-fold-decision.md).

**Origin** Second audit section 3.1, item 3. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. List which hosts have a post-turn hook. Where a host has hooks, hook capture (E19-T01) already captures the turn, so say which hosts the check actually helps.
2. Where it helps, write the check and its tests on scripted chats.

## Acceptance criteria

- [ ] RULE-49-03. In hosts with a post-turn hook, one check per turn finds a turn with no capture and records it as missed, or writes the displayed answer if the decision allows, never twice. Hosts without such a hook are listed as uncovered.

## Verification

```sh
hence query explain ready-post-turn-check development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The scripted completion adapter records a miss once across processes without writing a reply. The coverage table in the probe README explains why the existing host observations do not demonstrate a live turn binding. Reopen for cross-turn folding or a duplicate check.
