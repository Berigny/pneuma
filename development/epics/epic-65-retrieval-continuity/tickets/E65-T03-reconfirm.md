# E65-T03 · Ask once for fresh support without disclosing the old value

## Record

```record
trace = "ticket-walk/0"
subject = "task:reconfirm"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Ask once for fresh support without disclosing the old value."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-03"
says = "Compare unattended recall with one optional neutral request on old and new targets. Distinguish restatements, changed answers, refusals and blocked evidence. Measure assistance cost, safety and delayed replay at source cuts."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/findings/03-historical-asks.md" },
  { path = "development/tools/test_epic65_asks.py" },
  { path = "spikes/assistant-eval/reconfirm_report.py" },
  { path = "spikes/assistant-eval/tests/rare_retention.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/assistant-eval/tests/rare_retention/reconfirm.rs" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/03-reconfirm.md" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_epic65_asks.py -v", by = "local" },
  { command = "python3 -I spikes/assistant-eval/reconfirm_report.py target/phase62", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use only visible words and the checked cut for the decision. Respect refusals and silence. Include unanswered and mismatched replies, a fresh witness, superseded and ambiguous evidence, repeated questions, stale loans and loss of either side. Never suggest old values or imply independent corroboration. Keep the original 200 probes separate.

## Acceptance criteria

- [ ] RULE-65-03. Compare unattended recall with one optional neutral request on old and new targets. Distinguish restatements, changed answers, refusals and blocked evidence. Measure assistance cost, safety and delayed replay at source cuts.

## Verification

```sh
hence query explain ready-reconfirm development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention
```

## Result

The [optional trial](../findings/03-reconfirm.md) gave 3/10 new reports from ten offers and two unattended reports 23 periods later. The [historical estimate](../findings/03-historical-asks.md) shows why an unsolicited first question would arrive too early on 11/12 topics. No assisted response changes the old recall score.
