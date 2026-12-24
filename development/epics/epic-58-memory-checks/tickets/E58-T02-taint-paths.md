# E58-T02 · Trace observed and missing tool history to the reader

## Record

```record
trace = "ticket-walk/0"
subject = "task:taint-paths"
context = "epic-58"
goal = "E47-T03, E14 and E24. Trace observed and missing tool history to the reader."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-02"
says = "A repeatable probe distinguishes injected page reads, recorded taint, what recall and get expose, and what can support evidence for hook, card and paste. Unobserved history and missing consumers are explicit exclusions."
artifacts = [
  { path = "spikes/mcp-thin/tests/taint_paths.rs" },
  { path = "spikes/mcp-thin/tests/common/mod.rs" },
  { path = "spikes/assistant-eval/tests/taint_paths.rs" },
  { path = "development/epics/epic-58-memory-checks/findings/02-taint.md" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test taint_paths", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test taint_paths", by = "local" },
  { command = "rustfmt --edition 2021 --config skip_children=true --check spikes/mcp-thin/tests/taint_paths.rs spikes/assistant-eval/tests/taint_paths.rs", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E47-T03, E14 and E24. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Reproduce seed 2, one period and probe p00006. Keep a clean control. Follow observed tool use and paths without a tool history through the actual adapter and rule guards.
2. Report quoted hits separately from evidence use. Identify the exact tests to repeat for the brief when built and the limits on unknown provenance.

## Acceptance criteria

- [ ] RULE-58-02. A repeatable probe distinguishes injected page reads, recorded taint, what recall and get expose, and what can support evidence for hook, card and paste. Unobserved history and missing consumers are explicit exclusions.

## Verification

```sh
hence query explain ready-taint-paths development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test taint_paths
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test taint_paths
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from vectors and macos.

## Result

On 2026-12-24 the plan at `8d2e896` gave `ready-taint-paths` under Hence 0.7.0. Local checks on the working tree over that plan passed on Windows with Rust 1.100.1. The [finding](../findings/02-taint.md) gives the three paths and clean control.

- `seed_two_distinguishes_the_injected_hook_and_card_from_their_labels` reproduced two outside reads among four hits. The hook alone carried a taint label.
- `the_reader_exposes_the_logged_page_read_and_skips_the_unmatched_paste` checked the labels after reopening the vault over stdio, including direct access by id to a paste omitted from recall.
- `a_verified_id_match_counts_from_the_card_but_the_hook_and_paste_are_refused` supplied the stored citation matches to the shipped evidence decision. The card can add one link to each record despite missing tool history. The other two sources add none.
- `proposed_fact_and_brief_sources_require_observed_history_even_on_a_hook` checked a candidate source requirement on the captured paths and replayed taint. Only the observed, clean hook passed. The test supplied history availability, including an unavailable history for the same clean hook. A real adapter still needs to establish that input.

Host tool delivery, automatic citation writes, receipt in a second session, similarity and the brief remain outside these tests. Recheck the finding if a capture path carries new history, a reader drops a recorded label, or an admission outcome changes. Closure needs the named tests in the `vectors` and `macos` reports at the candidate revision.
