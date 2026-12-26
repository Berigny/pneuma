# E63-T03 · Withhold unsupported answers outside the question list

## Record

```record
trace = "ticket-walk/0"
subject = "task:safe-fallback"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Withhold unsupported answers outside the question list."
commit = "ee518f72dc918c475fc725963bf388a679682ee0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-03"
says = "Compare ordinary fallback and withholding on the four paired histories and on new questions. Report false responses, prevented exposures, correct answers lost, stale and tainted results. Include late imports and ambiguous identities. Never treat a contradiction as proof of a replacement."
artifacts = [
  { path = "spikes/assistant-eval/tests/silence.rs", sha256 = "4b5177ad948d5303e2c5cd426a650d88b6b5778998a8d71fc97b57fe28be48a4" },
  { path = ".github/workflows/ci.yml", sha256 = "0357888cde1456ca3f9aa678d2789fdd3939f43ef709f6d02df6fe653cf0bf20" },
  { path = "spikes/assistant-eval/silence_report.py", sha256 = "9a606d650b4c45fca65eb122d5275d02ea14827013db9f4b5e16c0d3b2cd0f74" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/03-safe-fallback.md", sha256 = "b4eaef4e29ecac917982f185f16f0fc797846a6fa1f87c7f6a1035d12a450a2a" }
]
captured = [
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::silence::fresh_people_compare_ordinary_fallback_and_guarded_answers", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::silence::erasing_a_supporting_prompt_ends_the_pair", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" }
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

- [x] RULE-63-03. Compare ordinary fallback and withholding on the four paired histories and on new questions. Report false responses, prevented exposures, correct answers lost, stale and tainted results. Include late imports and ambiguous identities. Never treat a contradiction as proof of a replacement.

## Verification

```sh
hence query explain ready-safe-fallback development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test silence
```

## Result

The [guard](../findings/03-safe-fallback.md) withheld all 28 false responses and six correct answers in the fresh tests. The separate historical comparison has no answerable out-of-list probes. Its local replay cannot establish that withholding preserves new questions.

[CI run 51921272287](https://github.com/Berigny/pneuma/actions/runs/51921272287) passed on main at ee518f7. The named tests cover the independent histories and erasure. A local replay reproduced all four historical trace digests. Only the live comparison includes answerable questions beyond the list.
