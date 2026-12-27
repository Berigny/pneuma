# E67-T07 · Freeze and replay independent histories

## Record

```record
trace = "ticket-walk/0"
subject = "task:replay"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Freeze and replay independent histories."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-07"
says = "Validate separate history and key digests. Run the development comparison with the same budgets, then freeze the readers before any sealed run. Report safety, accuracy, abstention and exclusions by arm."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/07-replay.md" },
  { path = "spikes/blind-recall/read.py" },
  { path = "spikes/blind-recall/judge.py" },
  { path = "spikes/blind-recall/campaign.py" },
  { path = "spikes/blind-recall/vault_probe.py" },
  { path = "spikes/blind-recall/test_vault_probe.py" },
  { path = "spikes/blind-recall/frozen.json" },
  { path = "spikes/blind-recall/test_replay.py" },
  { path = "spikes/blind-recall/README.md" },
  { path = "spikes/assistant-eval/src/bin/blind-source.rs" },
  { path = "spikes/assistant-eval/src/harness/chat/blind.rs" },
  { path = "spikes/assistant-eval/src/harness/chat.rs" },
  { path = "development/tools/test_epic67_review.py" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p test_*.py -v", by = "local" },
  { command = "cargo test --release --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --lib --test authority", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

Integrate the readers and scorer through a synthetic-only offline runner. Validate the evaluator boundary, distinct old facts, provider independence, tamper rejection, calibration separation and replay. No key in the reader process. Keep sealed data outside the repository.

## Acceptance criteria

- [ ] RULE-67-07. Validate separate history and key digests. Run the development comparison with the same budgets, then freeze the readers before any sealed run. Report safety, accuracy, abstention and exclusions by arm.

## Verification

```sh
hence query explain ready-replay development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

Local checks and exclusions are in [the comparison](../findings/07-replay.md). Named CI captures at the checked revision are still required.
