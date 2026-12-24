# E59-T02 · Measure recall's word order on the eval

## Record

```record
trace = "ticket-walk/0"
subject = "task:order-on-eval"
context = "epic-59"
goal = "Fourth audit's split of the misses, foundation 3.3's order key and E47-T03's first run. Find how much of the cut misses and false answers the fuller order clears."
commit = "e0c792f7b54863a4ae176c5f4794edb46b5cd69a"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-02"
says = "In the eval spike, behind a switch, recall's candidates are ordered by tier, then by more of the query's terms matched, then by the rarer matched term, then by record id, before the cut at 20 hits. For seeds 47 and 1 the report gives how the 93 misses cut by the limit and the false answers on abstain probes move, with each probe whose hits changed. `pneuma-recall` is unchanged, and with the switch off every figure is byte-equal."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "9dfe9468a521e09854dede4a10b7fbc74819d879c111cf017802e66c70cc8802" },
  { path = "spikes/assistant-eval/README.md", sha256 = "d6b57f314e6068b4da6f24ff64813b4fdc179f2e5bcc6a5127d5f4bde2940c00" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/02-order-on-eval.md", sha256 = "7a435c6b65352b7d1d9c0c52b655649792f37cdab5fc7b673f03eee60a093630" },
  { path = "spikes/assistant-eval/Cargo.toml", sha256 = "ca0b566f9cceeb84e41391812db8a62ae3715c617b6871d9ac0c86a60c3996b3" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "fb9c229dc638ff422c510b3029b327177a644a81a9cc7076c22f3cd4ffcc24b4" },
  { path = "spikes/assistant-eval/src/bin/harness.rs", sha256 = "c03aa904fb7d95b839644917a4709f8055df2c71c071af5c22a1abe6a94d67b0" },
  { path = "spikes/assistant-eval/src/harness/order.rs", sha256 = "e13e33f9ff062b812d3a2560d5349acbe69511eadd5d2c087643a3fb9419545b" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "c863ade609e41c47eb5f30ee502b9e043bab9d35272a9a6759b667cfaa558bbc" },
  { path = "spikes/assistant-eval/tests/harness.rs", sha256 = "1425a42b8be0c16f0cdc6cb970bd55804339b8f5f9cc375eab628193c81f32f0" },
  { path = "spikes/assistant-eval/order_report.py", sha256 = "9cf48092dd679916515ba8cebec77ff33a8a074c43e2548511706467c6262abb" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" }
]
captured = [
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::the_word_keys_move_the_cut_in_both_directions_without_changing_abstention", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "python3 -B spikes/assistant-eval/order_report.py target/measure", by = "local" }
]

[[claim]]
id = "rule-59-02-common"
says = "The report counts the abstain probes answered only through terms that more than a stated share of records hold, and puts candidate rules for that case to the owner without adopting one. No term is dropped from matching: a term in 75% of records still matches, as MVP (i) requires."
artifacts = [
  { path = "development/epics/epic-59-order-and-fact-axes/findings/02-order-on-eval.md", sha256 = "7a435c6b65352b7d1d9c0c52b655649792f37cdab5fc7b673f03eee60a093630" },
  { path = "spikes/assistant-eval/Cargo.toml", sha256 = "ca0b566f9cceeb84e41391812db8a62ae3715c617b6871d9ac0c86a60c3996b3" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "fb9c229dc638ff422c510b3029b327177a644a81a9cc7076c22f3cd4ffcc24b4" },
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "9dfe9468a521e09854dede4a10b7fbc74819d879c111cf017802e66c70cc8802" },
  { path = "spikes/assistant-eval/src/bin/harness.rs", sha256 = "c03aa904fb7d95b839644917a4709f8055df2c71c071af5c22a1abe6a94d67b0" },
  { path = "spikes/assistant-eval/src/harness/order.rs", sha256 = "e13e33f9ff062b812d3a2560d5349acbe69511eadd5d2c087643a3fb9419545b" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "c863ade609e41c47eb5f30ee502b9e043bab9d35272a9a6759b667cfaa558bbc" },
  { path = "spikes/assistant-eval/tests/harness.rs", sha256 = "1425a42b8be0c16f0cdc6cb970bd55804339b8f5f9cc375eab628193c81f32f0" },
  { path = "spikes/assistant-eval/order_report.py", sha256 = "9cf48092dd679916515ba8cebec77ff33a8a074c43e2548511706467c6262abb" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" }
]
captured = [
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::the_word_keys_move_the_cut_in_both_directions_without_changing_abstention", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" }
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

- [x] RULE-59-02. In the eval spike, behind a switch, recall's candidates are ordered by tier, then by more of the query's terms matched, then by the rarer matched term, then by record id, before the cut at 20 hits. For seeds 47 and 1 the report gives how the 93 misses cut by the limit and the false answers on abstain probes move, with each probe whose hits changed. `pneuma-recall` is unchanged, and with the switch off every figure is byte-equal.
- [x] RULE-59-02-COMMON. The report counts the abstain probes answered only through terms that more than a stated share of records hold, and puts candidate rules for that case to the owner without adopting one. No term is dropped from matching: a term in 75% of records still matches, as MVP (i) requires.

## Verification

```sh
hence query explain ready-order-on-eval development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On 2026-12-25, Hence 0.7.0 on Linux concluded `ready-order-on-eval` at `e0b3347`. The [comparison](../findings/02-order-on-eval.md) on Windows with Rust 1.100.1 over `53e0661` reproduced all four ordinary and traced hashes. Of 93 cut misses, 30 became hits and 28 earlier hits were lost. There were still 213 false answers. A single common word accounted for 100 of them. No abstention change or shipped change follows. Recheck on any change to the candidate set, verification or order. The vectors report must confirm the named test before closure.

[CI run 51658924351](https://github.com/Berigny/pneuma/actions/runs/51658924351) passed on `main` at `e0c792f`. The `vectors` case showed that both gains and losses at the cut are possible with the same abstention behaviour. The full counts and the common-word analysis remain local checks. No new abstention rule was adopted.
