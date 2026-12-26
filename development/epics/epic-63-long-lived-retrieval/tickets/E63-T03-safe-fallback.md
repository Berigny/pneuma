# E63-T03 · Withhold unsupported answers outside the question list

## Record

```record
trace = "ticket-walk/0"
subject = "task:safe-fallback"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Withhold unsupported answers outside the question list."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-03"
says = "Compare ordinary fallback and withholding on the four paired histories and on new questions. Report false responses, prevented exposures, correct answers lost, stale and tainted results. Include late imports and ambiguous identities. Never treat a contradiction as proof of a replacement."
artifacts = [
  { path = "spikes/assistant-eval/tests/silence.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/assistant-eval/silence_report.py" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/03-safe-fallback.md" }
]
checks = [
  { command = "python3 -I spikes/assistant-eval/silence_report.py target/phase63", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test silence", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-63.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Keep the original 364 silence controls and 1,046 positive requests visible. Use the 94 unrecognised controls as a separate split. Include out-of-list answerable questions, a second person and supported paraphrases. Do not select by scoring label.

## Acceptance criteria

- [ ] RULE-63-03. Compare ordinary fallback and withholding on the four paired histories and on new questions. Report false responses, prevented exposures, correct answers lost, stale and tainted results. Include late imports and ambiguous identities. Never treat a contradiction as proof of a replacement.

## Verification

```sh
hence query explain ready-safe-fallback development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test silence
```

## Result

The [guard](../findings/03-safe-fallback.md) withheld all 28 false responses and six correct answers in the fresh tests. The separate historical comparison has no answerable out-of-list probes. Its local replay cannot establish that withholding preserves new questions.
