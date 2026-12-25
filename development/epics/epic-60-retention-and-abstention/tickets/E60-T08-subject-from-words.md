# E60-T08 · Identify the subject from the question alone

## Record

```record
trace = "ticket-walk/0"
subject = "task:subject-from-words"
context = "epic-60"
goal = "Owner follow-up to the class and related reader comparisons. Identify the subject from the question alone."
commit = "c153ccadf5a3f88f147a2657f9c697b483e162d1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-08"
says = "Compare routing from question words alone with the supplied assignment on matched histories. Count correct, unresolved and wrong identifications and answers. Check ambiguous names, missing scope and held-out wording across both subject frames without key access."
artifacts = [
  { path = "spikes/assistant-eval/tests/affinity.rs", sha256 = "4c4bb1c4fd71b56c71c72af3b5ad7020febf95595e7eea288bb56128024ea51a" },
  { path = "spikes/assistant-eval/tests/affinity/selective.rs", sha256 = "9caedc5004292adb105a2671f50b7554a3b513be7842afeb4f311662e2ac9630" },
  { path = "spikes/assistant-eval/tests/affinity/sources.rs", sha256 = "8a6dc90c351573687608ac065044e18c942910ad832a06278fcee693941cd704" },
  { path = "spikes/assistant-eval/tests/affinity/walk.rs", sha256 = "5cdc5fbf51e54ecffea2305c66a561510f291dbd115465bf35cd492e151fd597" },
  { path = "spikes/assistant-eval/tests/affinity/cases.rs", sha256 = "1c9f26a9a389d0a77828c8e89bf9bc9a686a15dea5bbdc33d3ee888bf1f3ec1e" },
  { path = "spikes/assistant-eval/tests/affinity/natural.rs", sha256 = "06838b0c3b032711248f57548b126b1f903573fc34ea502165f33a85c58feeeb" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/08-subject-from-words.md", sha256 = "7937d521de13cb24081f5498e017a620a9cd1fb4aee72ba4a986afee904fbf6e" }
]
captured = [
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::natural::missing_employer_evidence_cannot_resolve_two_survey_initiators", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::natural::resolve_both_frames_only_when_the_words_narrow_the_scope", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::natural::names_aliases_collisions_and_out_of_scope_rows", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::natural::compare_words_with_assignments_on_the_same_checked_histories", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" },
  { run = "51766302057", job = "vectors", test = "pneuma-assistant-eval::affinity::words_and_screening_preserve_silence_and_require_an_explicit_time_cue", report = "d6200217b04a7f27da8e958c8a4d07f87c8a6ae32a2778e4598d8618f670e283" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity words_and_screening", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity natural::", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T06](E60-T06-class-affinity.md), [E60-T07](E60-T07-related-reader.md). See the [review](../findings/SYNTHESIS.md) and [subject walk](../../../../docs/contracts/subject-walk.md).

## Tasks

1. Supply only question words to the identifier. Use a scoped inventory visible before the question. Exercise both frames, alternate wording and incomplete or ambiguous requests. No key, task hint, hidden role, answer value or future material.
2. Pair with the supplied assignment. Report identification separately from retrieval, lost answers and responses where silence was required. Keep related material separate from proof.

## Acceptance criteria

- [x] RULE-60-08. Compare routing from question words alone with the supplied assignment on matched histories. Count correct, unresolved and wrong identifications and answers. Check ambiguous names, missing scope and held-out wording across both subject frames without key access.

## Verification

```sh
hence query explain ready-subject-from-words development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity natural::
```

## Result

Local [comparison](../findings/08-subject-from-words.md). The strict reader identified five of 24 people per history from the original questions. Eight pairs of intentions had identical wording. A time qualifier resolved the separate eight-request panel on the large histories. Reopen with unscripted wording or without supplied directory attributes.

[CI run 51766302057](https://github.com/Berigny/pneuma/actions/runs/51766302057) passed on main at c153cca. The named cases compare wordings on the same scoped histories and cover both frames, incomplete evidence, ambiguous names and time qualifiers. The vocabulary and directory are synthetic.
