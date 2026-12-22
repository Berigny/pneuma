# E49-T04 · Rerun the restatement eval in each host

## Record

```record
trace = "ticket-walk/0"
subject = "task:host-rerun"
context = "epic-49"
goal = "E19-T04 and the end-to-end capture review. Measure the restatement and final-reply capture rates in each host."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-04"
says = "The 60-turn eval reports the original pre-call rate and its one-sided 95% lower bound for each host, classifies misses and identifies the comparison selected in E49-T01 for the 95% target."
artifacts = [
  { path = "development/epics/epic-49-capture-card-reliability/findings/01-rerun.md" },
  { path = "spikes/clients/card/compare.py" }
]

[[claim]]
id = "rule-49-04-final-reply"
says = "For a host with complete observations, the report gives the rate of completed turns with one stored capture whose text matches the final visible reply and its one-sided 95% lower bound. For incomplete host coverage it gives the missing count. The correction case detects a stale pre-call capture."
artifacts = [
  { path = "development/epics/epic-49-capture-card-reliability/findings/01-rerun.md" },
  { path = "spikes/clients/card/compare.py" },
  { path = "spikes/clients/card/test_card.py" }
]
```

## Summary

**Role** engineer. **Depends on** [E49-T02](E49-T02-fold-repeats.md), [E49-T03](E49-T03-post-turn-check.md).

**Origin** [E19-T04's pre-call comparison](../../epic-19-client-tests/tickets/E19-T04-capture-card-tests.md#result) and the completed-reply measurement requested in the review of [End-to-End Arguments in System Design](https://agent-comms.anuna.io/papers/distributed/end-to-end-arguments-in-system-design/). Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Rerun headless Claude Code with `drive.py`.
2. With the owner, rerun Claude Desktop after restarting it on the fixed probe.
3. Keep E19-T04's table for the original pre-call comparison. Show which comparison E49-T01 puts against the design's 95% target and give the selected rate where measurable.
4. Observe the final visible reply through the host, independently of the capture call and its card, and tie it to the same completed turn as the capture. Compare its text with the stored capture using the eval's existing normalisation. Count a success when the turn has exactly one stored capture and its text matches. Keep every completed scripted turn in the denominator. If the host leaves any final reply unobserved, report the observed and missing counts and mark the full rate unmeasured.
5. Add a deterministic probe test where the capture matches the pre-call reply and the visible reply ends with a correction. Check that the original comparison passes and the completed-reply comparison records a mismatch. Keep the scripted comparison and the live per-host results identifiable in the report.

## Acceptance criteria

- [ ] RULE-49-04. The 60-turn eval reports the original pre-call rate and its one-sided 95% lower bound for each host, classifies misses and identifies the comparison selected in E49-T01 for the 95% target.
- [ ] RULE-49-04-FINAL-REPLY. For a host with complete observations, the report gives the rate of completed turns with one stored capture whose text matches the final visible reply and its one-sided 95% lower bound. For incomplete host coverage it gives the missing count. The correction case detects a stale pre-call capture.

## Verification

```sh
hence query explain ready-host-rerun development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'
python3 -I spikes/clients/card/compare.py --cards "$HOME/pneuma-probe/cards"
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
