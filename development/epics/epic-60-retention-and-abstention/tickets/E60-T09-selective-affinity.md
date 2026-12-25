# E60-T09 · Filter related material before spending context

## Record

```record
trace = "ticket-walk/0"
subject = "task:selective-affinity"
context = "epic-60"
goal = "Owner follow-up to the class and related reader comparisons. Filter related material before spending context."
commit = "c153ccadf5a3f88f147a2657f9c697b483e162d1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-09"
says = "Compare selective traversal with the full affinity walk and a direct scan at the same cuts and budgets. Record irrelevant promotions, context saved, lost hits, false responses and blocked sources. Check both frames and disclose the cost of screening."
artifacts = [
  { path = "spikes/assistant-eval/tests/affinity.rs", sha256 = "4c4bb1c4fd71b56c71c72af3b5ad7020febf95595e7eea288bb56128024ea51a" },
  { path = "spikes/assistant-eval/tests/affinity/natural.rs", sha256 = "06838b0c3b032711248f57548b126b1f903573fc34ea502165f33a85c58feeeb" },
  { path = "spikes/assistant-eval/tests/affinity/sources.rs", sha256 = "8a6dc90c351573687608ac065044e18c942910ad832a06278fcee693941cd704" },
  { path = "spikes/assistant-eval/tests/affinity/walk.rs", sha256 = "5cdc5fbf51e54ecffea2305c66a561510f291dbd115465bf35cd492e151fd597" },
  { path = "spikes/assistant-eval/tests/affinity/cases.rs", sha256 = "1c9f26a9a389d0a77828c8e89bf9bc9a686a15dea5bbdc33d3ee888bf1f3ec1e" },
  { path = "spikes/assistant-eval/tests/affinity/selective.rs", sha256 = "9caedc5004292adb105a2671f50b7554a3b513be7842afeb4f311662e2ac9630" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/09-selective-affinity.md", sha256 = "f2c3a94fc5405574d85c7870ab4d2bd56192fea122f5acbd5af3ca22214b783f" }
]
captured = [
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::selective::a_cross_class_veto_survives_hidden_rows_and_changes_only_on_a_fresh_cut", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::selective::expired_assignments_cannot_contribute_even_via_a_learned_route", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::selective::selective_matches_direct_inspection_before_both_budgets", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::words_and_screening_preserve_silence_and_require_an_explicit_time_cue", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity words_and_screening", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity selective::", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T06](E60-T06-class-affinity.md), [E60-T07](E60-T07-related-reader.md). See the [review](../findings/SYNTHESIS.md) and [subject walk](../../../../docs/contracts/subject-walk.md).

## Tasks

1. Keep both frames and their constraint and adaptation checks. Compare a broad walk, a selective walk and an exhaustive reference. Screen before the budget. Never remove a conflict from the check or promote a link to evidence.
2. Pair on identical histories including distractors, missing assignments, expired material and rare targets. Count irrelevant material, budget, losses, gains and unsafe disclosures. Report separately which inputs still require identification.

## Acceptance criteria

- [x] RULE-60-09. Compare selective traversal with the full affinity walk and a direct scan at the same cuts and budgets. Record irrelevant promotions, context saved, lost hits, false responses and blocked sources. Check both frames and disclose the cost of screening.

## Verification

```sh
hence query explain ready-selective-affinity development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity selective::
```

## Result

Local [comparison](../findings/09-selective-affinity.md). Role screening saved 54,815 estimated tokens across two histories at normal budget and gained ten hits. At six places it gained none. Reopen for missing assignments, multiple legitimate answers or learned subject labels. The comparison still uses a supplied task for final checking.

[CI run 51766302057](https://github.com/Berigny/pneuma/actions/runs/51766302057) passed on main at c153cca. The named cases compare the full and selective walks with a direct scan, including assignment sensitivity, expiry, the complete conflict check and the words-only path. Wall time is a local observation.
