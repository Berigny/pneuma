# E60-T01 · Trace rare misses and test reasons for silence

## Record

```record
trace = "ticket-walk/0"
subject = "task:retrieval-diagnosis"
context = "epic-60"
goal = "E47-T03, E52-T07, E59-T02 and E59-T03. Separate failures to retain from failures to match, and measure the cost of two reasons for silence."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-01"
says = "On the synthetic harness, count each eligible rare probe once per age threshold and split ordinary misses by the original trace causes. Keep all rolled-off misses separate from their rare subset and refuse a missing or inconsistent pairing."
artifacts = [
  { path = "spikes/assistant-eval/retrieval.py" },
  { path = "spikes/assistant-eval/rerun.py" },
  { path = "development/tools/test_retrieval.py" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/01-diagnosis.md" }
]
checks = [
  { command = "python3 -I -m unittest discover -s development/tools -p 'test_retrieval.py' -v", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/measure 47-92 47-276 1-92 1-276", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/epic60 6001-92 6002-276", by = "local" }
]

[[claim]]
id = "rule-60-01-silence"
says = "Measure a single common matching term on ordered hits and exact coverage of the requested subjects on the residence probes. Decisions read neither keys nor future turns. Report false responses prevented and hits lost on the original runs and separate fresh seeds."
artifacts = [
  { path = "spikes/assistant-eval/retrieval.py" },
  { path = "spikes/assistant-eval/rerun.py" },
  { path = "development/tools/test_retrieval.py" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/01-diagnosis.md" }
]
checks = [
  { command = "python3 -I -m unittest discover -s development/tools -p 'test_retrieval.py' -v", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/measure 47-92 47-276 1-92 1-276", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/epic60 6001-92 6002-276", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** E47-T03, E52-T07, E59-T02 and E59-T03. Separate failures to retain from failures to match, and measure the cost of two reasons for silence. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Join the generated person to the run by hash. Reconcile age totals to the harness and classify the original misses using E52’s precedence. A post-cut diagnosis may read the key.
2. For a nonempty result, try withholding when its only matched word occurs in more than one tenth of the indexed records. Separately, for the six scripted residence questions, require every requested name in a returned residence statement available at the cut. Freeze those tests before looking at seeds 6001 and 6002.
3. Check boundary cases, incomplete rows, both question wordings and lost hits. Keep withheld answers separate from successful recall. Publish the counts and limitations in the finding.

## Acceptance criteria

- [ ] RULE-60-01. On the synthetic harness, count each eligible rare probe once per age threshold and split ordinary misses by the original trace causes. Keep all rolled-off misses separate from their rare subset and refuse a missing or inconsistent pairing.
- [ ] RULE-60-01-SILENCE. Measure a single common matching term on ordered hits and exact coverage of the requested subjects on the residence probes. Decisions read neither keys nor future turns. Report false responses prevented and hits lost on the original runs and separate fresh seeds.

## Verification

```sh
hence query explain ready-retrieval-diagnosis development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I -m unittest discover -s development/tools -p 'test_retrieval.py' -v
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

On 2026-12-25, Hence 0.7.0 confirmed readiness in the new plan. The [diagnosis](../findings/01-diagnosis.md) used the harness at `540a312` on Windows. The vault and window both missed all 200 original and 103 fresh rare probes at least three months old. On the fresh scripts the common-word check prevented 51 false responses but lost 26 hits. Exact subject coverage caught all 282 absent-subject controls while retaining 149 responses with stale versions. The full comparisons are local checks. No five-year result or product change follows. Reopen for a changed trace, cut, template, pairing or score.
