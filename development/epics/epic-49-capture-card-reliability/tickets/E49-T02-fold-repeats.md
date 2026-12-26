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
  { path = "spikes/clients/card/test_card.py" },
  { path = "spikes/clients/card/recorded/20261226/SHA256SUMS" }
]
checks = [
  { command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'", by = "local" },
  { command = "python3 spikes/clients/card/drive.py --claude ~/.local/bin/claude --out DIR --work DIR", by = "local" },
  { command = "python3 -B spikes/clients/card/compare.py --cards spikes/clients/card/recorded/20261226/cards", by = "local" }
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

**A recorded run to replay (2026-12-26).** E19-T04's logs were removed as its procedure asks, so they cannot be replayed. The same sixty scripted turns were run again in headless Claude Code 2.1.357 on the owner's Mac with `drive.py`, and the probe's and the driver's files are kept under [`recorded/20261226/`](../../../../spikes/clients/card/recorded/20261226/SHA256SUMS): names, counts, times and hashes, no text. A replay through `compare.py` gives 60 of 60 single writes before the fold and 60 of 60 after it, with no repeat to fold; the rate is 100.0% with a one-sided 95% lower bound of 95.1%. Four tests replay the run, check each file against the list, check that no value is prose, and fold a repeat made from the run's own first turn.

The run shows the fold leaves a clean run alone. It does not show the fold lifting a live rate, because this client repeated no call: 52 to 57 of 60 stays a reconstruction of E19-T04's counts. Every turn had text after the call, so this is the pre-call comparison and not the final visible reply, which is E49-T04's. The host supplied no turn key, so the probe's own fold ran only in the unit tests. Not closed here: the box stays unticked and the record unpinned until a CI run passes with the macOS job, which runs these tests.
