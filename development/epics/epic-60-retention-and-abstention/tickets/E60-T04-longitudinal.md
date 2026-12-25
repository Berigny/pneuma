# E60-T04 · Compare one, three and five years on fresh people

## Record

```record
trace = "ticket-walk/0"
subject = "task:longitudinal"
context = "epic-60"
goal = "E60-T02 and E60-T03. Show what survival and abstention cost over time under fixed histories."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-04"
says = "Report paired controls for one, three and five simulated years, denominators for ages of three, twelve and sixty months, false responses against the strict under-five-percent target, lost hits and closed or tainted disclosures. Empty cohorts are unmeasured. Keep these spike results separate from E47-T04."
artifacts = [
  { path = "spikes/assistant-eval/longitudinal.py" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/04-longitudinal.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T02](E60-T02-retention-replay.md), [E60-T03](E60-T03-corroboration.md).

**Origin** E60-T02 and E60-T03. Show what survival and abstention cost over time under fixed histories. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Freeze scripts, policy versions and held-out seeds. Add probes at least 456 periods after a rare statement. A 456-period stream alone ends too early. Keep separate controls for the original runs.
2. Use identical log cuts and budgets for the plain window, ordinary recall and each candidate. Report paired wins and losses against the window. Include rare probes at each measured age and separate answers returned on the wrong subject, relationship or date. Report exact counts by source, wording, age and reader, including single-subject and multi-subject controls. Show both the numerator and denominator for each threshold. Keep the ordinary scoring bounds.
3. Compare retention and abstention separately and together. Report the history-of-use limitation and worst stale disclosure. A product proposal needs held-out recall above the plain window, a measurable rare-recall gain, zero closed disclosures, replay safety and a measured false-response rate strictly below five percent.

4. Compare the same widened queries with and without scoped walk visits. Use a union of complete regions and keep the ordinary candidates in both arms. Separate effects on ordering and the budget from evidence availability. Report which of 0, 1, 2, 3 and which completed constraint and adaptation passes were present on each paired win or loss. A step cannot restore a blocked source.

## Notes

[E60-T08](E60-T08-stated-facts.md) measured three readers of checked facts on the first run's scripts only. This ticket's fresh people and longer histories are where they should be read next: `--prototype stated-facts` runs them at the same cuts. Their lists are fitted to the script's wordings, which a fresh seed does not change, so a held-out seed tests retention and change and not the reading of text. Tasks and criteria are unchanged.

## Acceptance criteria

- [ ] RULE-60-04. Report paired controls for one, three and five simulated years, denominators for ages of three, twelve and sixty months, false responses against the strict under-five-percent target, lost hits and closed or tainted disclosures. Empty cohorts are unmeasured. Keep these spike results separate from E47-T04.

## Verification

```sh
hence query explain ready-longitudinal development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I spikes/assistant-eval/longitudinal.py --check
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

Record the revision, evidence, exclusions and reopening conditions at review.
