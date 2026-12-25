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
  { path = "spikes/term-fingerprint/Cargo.lock" },
  { path = "spikes/assistant-eval/Cargo.toml" },
  { path = "spikes/assistant-eval/Cargo.lock" },
  { path = "spikes/assistant-eval/src/lib.rs" },
  { path = "spikes/assistant-eval/src/axes.rs" },
  { path = "spikes/assistant-eval/rerun.py" },
  { path = "spikes/assistant-eval/retrieval.py" },
  { path = "spikes/assistant-eval/order_report.py" },
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/src/bin/harness.rs" },
  { path = "spikes/assistant-eval/src/harness/projection.rs" },
  { path = "spikes/assistant-eval/test_longitudinal.py" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/assistant-eval/longitudinal.py" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/04-longitudinal.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/term-fingerprint/Cargo.toml --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib", by = "local" },
  { command = "python3 -I spikes/assistant-eval/longitudinal.py target/longitudinal", by = "local" },
  { command = "python3 -I spikes/assistant-eval/longitudinal.py --check", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T02](E60-T02-retention-replay.md), [E60-T03](E60-T03-corroboration.md).

**Origin** E60-T02 and E60-T03. Show what survival and abstention cost over time under fixed histories. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

Use the archived seeds 47 and 1 at 92 and 276 periods. Hold out seeds 8201 at 92, 8202 at 276 and 8203 at 496 periods, including the extra tail for the oldest probes. Run the same policy on all seven histories. Separate added multi-subject controls. A further stress history at seed 8204 over 640 periods tests older sources separately because only one question in the planned set reached 456 periods.

1. Freeze scripts, policy versions and held-out seeds. Add probes at least 456 periods after a rare statement. A 456-period stream alone ends too early. Keep separate controls for the original runs.
2. Use identical log cuts and budgets for the plain window, ordinary recall and each candidate. Report paired wins and losses against the window. Include rare probes at each measured age and separate answers returned on the wrong subject, relationship or date. Report exact counts by source, wording, age and reader, including single-subject and multi-subject controls. Show both the numerator and denominator for each threshold. Keep the ordinary scoring bounds.
3. Compare retention and abstention separately and together. Report the history-of-use limitation and worst stale disclosure. A product proposal needs held-out recall above the plain window, a measurable rare-recall gain, zero closed disclosures, replay safety and a measured false-response rate strictly below five percent.

4. Compare the same widened queries with and without scoped walk visits. Use a union of complete regions and keep the ordinary candidates in both arms. Separate effects on ordering and the budget from evidence availability. Report which of 0, 1, 2, 3 and which completed constraint and adaptation passes were present on each paired win or loss. A step cannot restore a blocked source.

## Acceptance criteria

- [ ] RULE-60-04. Report paired controls for one, three and five simulated years, denominators for ages of three, twelve and sixty months, false responses against the strict under-five-percent target, lost hits and closed or tainted disclosures. Empty cohorts are unmeasured. Keep these spike results separate from E47-T04.

## Verification

```sh
hence query explain ready-longitudinal development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I spikes/assistant-eval/longitudinal.py --check
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

The [paired replay](../findings/04-longitudinal.md) reproduced all four original controls and found 82 of 200 missed rare probes, covering six of twelve distinct targets. On the fresh histories, only one of nine rare targets was retrieved. Higher aggregate retrieval and zero nonempty silence controls coexist with stale misses and losses against the window. Keep this experiment isolated. Reopen for explicit invalidation, independently witnessed assertions and new rare cohorts.

At `cdf0ce4` the repeated release replay matched all 32 local input, output and report files. [Run 51762802940](https://github.com/Berigny/pneuma/actions/runs/51762802940) then failed in the downstream term fingerprint build. Its independent lockfile needed the same two local dependencies as the evaluation harness. The follow-up refreshes that lockfile without changing any package version. The failed run supplies no evidence.
