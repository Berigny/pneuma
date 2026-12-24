# E52-T07 · Rerun the Epic 47 eval with each prototype

## Record

```record
trace = "ticket-walk/0"
subject = "task:prototype-rerun"
context = "epic-52"
goal = "Epic 47's harness. Rerun the Epic 47 eval with each prototype."
commit = "e0c792f7b54863a4ae176c5f4794edb46b5cd69a"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-07"
says = "The Epic 47 eval runs with each prototype on and off, and each one's effect on every measure is reported, including any loss."
artifacts = [
  { path = "spikes/assistant-eval/Cargo.toml", sha256 = "ca0b566f9cceeb84e41391812db8a62ae3715c617b6871d9ac0c86a60c3996b3" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "fb9c229dc638ff422c510b3029b327177a644a81a9cc7076c22f3cd4ffcc24b4" },
  { path = "spikes/term-fingerprint/Cargo.lock", sha256 = "30ad1e1bd732dec01357a4f1c012154ff00623cdf84a66e8856ec0268e775f5e" },
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "9dfe9468a521e09854dede4a10b7fbc74819d879c111cf017802e66c70cc8802" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "c863ade609e41c47eb5f30ee502b9e043bab9d35272a9a6759b667cfaa558bbc" },
  { path = "spikes/assistant-eval/src/bin/harness.rs", sha256 = "c03aa904fb7d95b839644917a4709f8055df2c71c071af5c22a1abe6a94d67b0" },
  { path = "spikes/assistant-eval/tests/harness.rs", sha256 = "1425a42b8be0c16f0cdc6cb970bd55804339b8f5f9cc375eab628193c81f32f0" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" },
  { path = "spikes/assistant-eval/README.md", sha256 = "d6b57f314e6068b4da6f24ff64813b4fdc179f2e5bcc6a5127d5f4bde2940c00" },
  { path = "development/epics/epic-52-lasting-facts/findings/02-rerun.md", sha256 = "b158e08c8c8df99e71dea4a58d29afe73b88b4b389ceab7fd796bb95c8b0306c" }
]
captured = [
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::the_matrix_preserves_the_original_run_and_scores_every_reader", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" },
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::an_unmatched_paste_matches_the_grammar_but_supports_no_answer", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" },
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::standalone_prompts_can_disclose_a_closed_fact_even_with_grading", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" },
  { run = "51658924351", job = "vectors", test = "pneuma-term-fingerprint::figures::figures_txt_is_a_fresh_report", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/term-fingerprint/Cargo.toml", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml", by = "local" },
  { command = "python3 -I spikes/assistant-eval/rerun.py target/measure", by = "local" }
]

[[claim]]
id = "rule-52-07-misses"
says = "For each prototype the rerun reports how many facts it derives from the eval's turns and how each cause of a miss in the first run moves: the reply lacks the term, neither turn holds it, a Collapsed paste, faded, rolled off, and cut by the limit. It sets the totals beside two lines taken from the fourth audit, total recall against the recent window's and paraphrased recall above 35% with false answers on abstain probes under 5%, and says plainly where a line is not met."
artifacts = [
  { path = "spikes/assistant-eval/Cargo.toml", sha256 = "ca0b566f9cceeb84e41391812db8a62ae3715c617b6871d9ac0c86a60c3996b3" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "fb9c229dc638ff422c510b3029b327177a644a81a9cc7076c22f3cd4ffcc24b4" },
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "9dfe9468a521e09854dede4a10b7fbc74819d879c111cf017802e66c70cc8802" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "c863ade609e41c47eb5f30ee502b9e043bab9d35272a9a6759b667cfaa558bbc" },
  { path = "spikes/assistant-eval/src/bin/harness.rs", sha256 = "c03aa904fb7d95b839644917a4709f8055df2c71c071af5c22a1abe6a94d67b0" },
  { path = "spikes/assistant-eval/tests/harness.rs", sha256 = "1425a42b8be0c16f0cdc6cb970bd55804339b8f5f9cc375eab628193c81f32f0" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" },
  { path = "spikes/assistant-eval/README.md", sha256 = "d6b57f314e6068b4da6f24ff64813b4fdc179f2e5bcc6a5127d5f4bde2940c00" },
  { path = "development/epics/epic-52-lasting-facts/findings/02-rerun.md", sha256 = "b158e08c8c8df99e71dea4a58d29afe73b88b4b389ceab7fd796bb95c8b0306c" }
]
captured = [
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::the_matrix_preserves_the_original_run_and_scores_every_reader", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" },
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::an_unmatched_paste_matches_the_grammar_but_supports_no_answer", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" },
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::standalone_prompts_can_disclose_a_closed_fact_even_with_grading", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml", by = "local" },
  { command = "python3 -I spikes/assistant-eval/rerun.py target/measure", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T03](E52-T03-valid-time.md), [E52-T04](E52-T04-lasting-class.md), [E52-T05](E52-T05-working-set.md), [E52-T06](E52-T06-paraphrase-bridge.md), [E52-T08](E52-T08-prompt-pairs.md).

**Origin** Epic 47's harness. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Run each prototype alone and all together on Epic 47's seeds. Run E52-T08's twice, with prompts ungraded and graded ([decision](../../../../docs/decisions.md#prompts-are-graded-as-replies-are)); state which sessions give a transcript copy.
2. Count, for each prototype, the facts it derives from the eval's turns at all. The harness does not yet use the lasting-facts spike, so wire each prototype in behind its own switch; with every switch off the first run's figures are byte-equal.
3. Report how each of the first run's six causes of a miss moves under each prototype, summed over the same four runs: 190 where the reply lacks the term, 27 where neither turn holds it, 192 Collapsed pastes, 141 faded, 52 rolled off and 93 cut by the limit.
4. Set the totals beside the fourth audit's lines ([synthesis](../../epic-59-order-and-fact-axes/findings/SYNTHESIS.md)): total recall against the recent window's 59%, and paraphrased recall above 35% with false answers on abstain probes under 5%. These runs are one and three years; the five-year lines are [E47-T04](../../epic-47-assistant-eval/tickets/E47-T04-full-run.md)'s. A line not met is reported as not met.
5. Report gains and losses per measure, and put the result to the owner. With E52-T08's result, ask whether the shipped recall should serve prompts ([decision](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead), item 3).

## Acceptance criteria

- [x] RULE-52-07. The Epic 47 eval runs with each prototype on and off, and each one's effect on every measure is reported, including any loss.
- [x] RULE-52-07-MISSES. For each prototype the rerun reports how many facts it derives from the eval's turns and how each cause of a miss in the first run moves: the reply lacks the term, neither turn holds it, a Collapsed paste, faded, rolled off, and cut by the limit. It sets the totals beside two lines taken from the fourth audit, total recall against the recent window's and paraphrased recall above 35% with false answers on abstain probes under 5%, and says plainly where a line is not met.

## Verification

```sh
hence query explain ready-prototype-rerun development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Scope change

Widened on 2026-12-25, before any work on it, from the [fourth audit's disposition](../../../roadmap.md#0d-work-from-the-fourth-audit): the count of derived facts, the six causes of a miss and the two lines (tasks 2 to 4, RULE-52-07-MISSES). Closing this ticket leaves [E52-T99](E52-T99-finalise.md) as the last of Epic 52, gives [E47-T05](../../epic-47-assistant-eval/tickets/E47-T05-eval-findings.md) its options with figures, and lets the reviewer record `prototype-rerun-approved` in [Epic 59](../../epic-59-order-and-fact-axes/README.md)'s plan, which opens E59-T07 and E59-T08.

## Result

On 2026-12-25, Hence 0.7.0 on Linux concluded `ready-prototype-rerun` at `e0b3347`. On Windows with Rust 1.100.1 and Python 3.13.11 the [four reruns](../findings/02-rerun.md) matched all four original outputs and all four trace hashes with the alternatives isolated. The six together recalled 502/1,046 against the window's 618 and returned something on 353/364 abstention probes. All 22 grammar matches came from pastes. None was used as evidence.

The proposal to the owner is to keep prompts out of shipped recall. Graded prompts alone exposed closed facts on 47 probes. The one- and three-year results say nothing about five years or a real similarity model. A different baseline hash, changed source eligibility or a different count on replay would reopen the comparison. The `vectors` job already runs the harness test target. Its named matrix, paste and closed-prompt cases need confirmation at the implementation commit before closure.

[CI run 51658924351](https://github.com/Berigny/pneuma/actions/runs/51658924351) passed on `main` at `e0c792f`. The `vectors` job passed the six-reader matrix, paste exclusion and closed-prompt cases. The dependent fingerprint report still matched a fresh run. The four full measurements remain local checks.
