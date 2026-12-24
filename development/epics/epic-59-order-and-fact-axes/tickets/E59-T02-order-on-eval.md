# E59-T02 · Measure recall's word order on the eval

## Record

```record
trace = "ticket-walk/0"
subject = "task:order-on-eval"
context = "epic-59"
goal = "Fourth audit's split of the misses, foundation 3.3's order key and E47-T03's first run. Find how much of the cut misses and false answers the fuller order clears."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-02"
says = "In the eval spike, behind a switch, recall's candidates are ordered by tier, then by more of the query's terms matched, then by the rarer matched term, then by record id, before the cut at 20 hits. For seeds 47 and 1 the report gives how the 93 misses cut by the limit and the false answers on abstain probes move, with each probe whose hits changed. `pneuma-recall` is unchanged, and with the switch off every figure is byte-equal."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/README.md" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/02-order-on-eval.md" },
  { path = "spikes/assistant-eval/Cargo.toml" },
  { path = "spikes/assistant-eval/Cargo.lock" },
  { path = "spikes/assistant-eval/src/bin/harness.rs" },
  { path = "spikes/assistant-eval/src/harness/order.rs" },
  { path = "spikes/assistant-eval/src/harness/trials.rs" },
  { path = "spikes/assistant-eval/tests/harness.rs" },
  { path = "spikes/assistant-eval/order_report.py" },
  { path = "spikes/assistant-eval/rerun.py" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "python3 -B spikes/assistant-eval/order_report.py target/measure", by = "local" }
]

[[claim]]
id = "rule-59-02-common"
says = "The report counts the abstain probes answered only through terms that more than a stated share of records hold, and puts candidate rules for that case to the owner without adopting one. No term is dropped from matching: a term in 75% of records still matches, as MVP (i) requires."
artifacts = [
  { path = "development/epics/epic-59-order-and-fact-axes/findings/02-order-on-eval.md" },
  { path = "spikes/assistant-eval/Cargo.toml" },
  { path = "spikes/assistant-eval/Cargo.lock" },
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/src/bin/harness.rs" },
  { path = "spikes/assistant-eval/src/harness/order.rs" },
  { path = "spikes/assistant-eval/src/harness/trials.rs" },
  { path = "spikes/assistant-eval/tests/harness.rs" },
  { path = "spikes/assistant-eval/order_report.py" },
  { path = "spikes/assistant-eval/rerun.py" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "python3 -B spikes/assistant-eval/order_report.py target/measure", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Fourth audit's split of the misses, foundation 3.3's order key and E47-T03's first run. **Feeds** Its figures go to [E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md), task 1, which builds the order in `pneuma-recall`, and to the ORDER claim of [E55-T05](../../epic-55-place-paths/tickets/E55-T05-filter-and-order.md). It closes neither. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Read the candidates as the recall contract's section 4.1 gives them, in the spike. Order them with the two word keys of foundation 3.3 between tier and record id, and check hits through the vault as recall does.
2. Rerun the first run's four runs with the switch on and off. Report recall, precision, right and false abstentions and the six causes of a miss for each, with bounds.
3. List each probe whose hits changed, and the smallest case of a gain and of a loss.
4. For the false answers on abstain probes, count how many rest on one common term alone. State candidate rules, such as a least share of the query's terms, and what each would cost in recall. Adopt none: an abstain reason is the recall set's, and a change to it is a rule version.
5. Shared depth with `near`, fade ticks, similarity and the unused count are not measured here; they stay with E15-T01.

## Acceptance criteria

- [ ] RULE-59-02. In the eval spike, behind a switch, recall's candidates are ordered by tier, then by more of the query's terms matched, then by the rarer matched term, then by record id, before the cut at 20 hits. For seeds 47 and 1 the report gives how the 93 misses cut by the limit and the false answers on abstain probes move, with each probe whose hits changed. `pneuma-recall` is unchanged, and with the switch off every figure is byte-equal.
- [ ] RULE-59-02-COMMON. The report counts the abstain probes answered only through terms that more than a stated share of records hold, and puts candidate rules for that case to the owner without adopting one. No term is dropped from matching: a term in 75% of records still matches, as MVP (i) requires.

## Verification

```sh
hence query explain ready-order-on-eval development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On 2026-12-25, Hence 0.7.0 on Linux concluded `ready-order-on-eval` at `e0b3347`. The [comparison](../findings/02-order-on-eval.md) on Windows with Rust 1.100.1 over `53e0661` reproduced all four ordinary and traced hashes. Of 93 cut misses, 30 became hits and 28 earlier hits were lost. There were still 213 false answers. A single common word accounted for 100 of them. No abstention change or shipped change follows. Recheck on any change to the candidate set, verification or order. The vectors report must confirm the named test before closure.
