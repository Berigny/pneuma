# E64-T02 · Resolve a subject when full names coincide

## Record

```record
trace = "ticket-walk/0"
subject = "task:same-name"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Resolve a subject when full names coincide."
commit = "4d5f2e6b3371f1f05e5b488d651d453c55fea5d6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-02"
says = "Keep same-name people separate on the strength of checked source evidence. Compare paraphrasing alone, extra scope and at most one neutral clarification. Report unresolved and wrong identities, disclosures, losses and inspection costs in both frames."
artifacts = [
  { path = "spikes/assistant-eval/tests/same_name.rs", sha256 = "1781fa16ff1e6430a75817d7cc6a14586cd0ae668f9a8b25b0b5e3d94af70c30" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "development/epics/epic-64-checked-retrieval/findings/02-same-name.md", sha256 = "f903009e726f34ef498b8222a418f11a3d67db2851db04f5570350fbfd4b191a" }
]
captured = [
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::same_name::checked_text_needs_a_witness_and_attribution_to_its_source", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::same_name::reassigning_the_same_desk_needs_a_date_and_respects_the_checked_cut", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::same_name::one_available_answer_cannot_settle_a_namesake_tie", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::same_name::erasure_cannot_rebind_a_namesakes_surviving_notes", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::same_name::same_names_need_extra_checked_scope_in_both_frames", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Keep the same text where testing a change in scope. Include collisions within the same team, a move over time, missing anchors, held-out language, invalid roles and a relation known for only one candidate. A known answer cannot break an identity tie. Never provide a task ID or a subject ID with the question.

## Acceptance criteria

- [x] RULE-64-02. Keep same-name people separate on the strength of checked source evidence. Compare paraphrasing alone, extra scope and at most one neutral clarification. Report unresolved and wrong identities, disclosures, losses and inspection costs in both frames.

## Verification

```sh
hence query explain ready-same-name development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name
```

## Result

See [scope and lineage](../findings/02-same-name.md). Explicit scope and one neutral exchange each recovered 8/9 eligible answers. Checked source chains prevented transfer between namesakes after erasure. The script uses one opening roster entry per source session.

[CI run 52020635047](https://github.com/Berigny/pneuma/actions/runs/52020635047) passed on main at 4d5f2e6. The five cases check both frames, moves, ties, witness requirements and the erasure regression.
