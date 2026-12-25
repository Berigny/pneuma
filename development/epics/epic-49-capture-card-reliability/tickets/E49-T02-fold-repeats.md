# E49-T02 · Fold repeated calls in the probe and replay the recorded eval

## Record

```record
trace = "ticket-walk/0"
subject = "task:fold-repeats"
context = "epic-49"
goal = "E49-T01's decision. Fold repeated calls in the probe and replay the recorded eval."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-02"
says = "The probe folds repeats as decided, answering a repeat with the first capture's id, and a replay of the recorded eval's logs gives the folded rate. No fold joins different text unless the decision says so."
artifacts = [
  { path = "spikes/clients/card/README.md" },
  { path = "spikes/clients/card/probe.py" },
  { path = "spikes/clients/card/compare.py" },
  { path = "spikes/clients/card/test_card.py" }
]
checks = [
  { command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E49-T01](E49-T01-fold-decision.md).

**Origin** E49-T01's decision. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Fold in `spikes/clients/card/probe.py` by session, turn and normalised text hash, as decided.
2. Count folds in `compare.py` and replay the recorded logs.
3. Test a repeat, a repeat with other text, a repeat in the next turn and a repeat from the other process.

## Acceptance criteria

- [ ] RULE-49-02. The probe folds repeats as decided, answering a repeat with the first capture's id, and a replay of the recorded eval's logs gives the folded rate. No fold joins different text unless the decision says so.

## Verification

```sh
hence query explain ready-fold-repeats development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The probes fold exact normalised repeats inside one bound turn across processes. The published categories reconstruct 57/60 pre-call successes. The original driver logs were unavailable, so their replay remains unmeasured and this ticket stays open.
