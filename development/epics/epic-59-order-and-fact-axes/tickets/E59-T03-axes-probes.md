# E59-T03 · Add probes across subjects, about the past and about what changed

## Record

```record
trace = "ticket-walk/0"
subject = "task:axes-probes"
context = "epic-59"
goal = "Fourth audit's condition for keeping the index and the eval proposal. Give the eval the questions that would tell an index on several axes from plain recall."
commit = "e0c792f7b54863a4ae176c5f4794edb46b5cd69a"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-03"
says = "Behind a switch, the eval generates three more kinds of probe from the seed, each with its answer taken from the synthetic person's profile: a question across two subjects, a question about a stated past period, and a question about what changed between two dates. The vault and each baseline are scored on them. With the switch off the stream, the probes and every figure of the first run are byte-equal."
artifacts = [
  { path = "spikes/assistant-eval/src/lib.rs", sha256 = "b90cb761ba20d114eebf526972cfa0c5bf575270a6e93b287253331635c1429d" },
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "9dfe9468a521e09854dede4a10b7fbc74819d879c111cf017802e66c70cc8802" },
  { path = "spikes/assistant-eval/README.md", sha256 = "d6b57f314e6068b4da6f24ff64813b4fdc179f2e5bcc6a5127d5f4bde2940c00" },
  { path = "docs/proposed-assistant-eval.md", sha256 = "e884a46d8b6fafa4b243e7695c6e28721dcf23a1294307e081d87a3387bfbd0e" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/03-axes-probes.md", sha256 = "f37bda4774b6697e0b7f8a864e48a8907891d7cf446763bbe6f851ed0c216413" },
  { path = "spikes/assistant-eval/src/main.rs", sha256 = "def658a2b1809769df2e741a94298cadaf22575650fea94af01fcaf6ebf2781e" },
  { path = "spikes/assistant-eval/src/bin/harness.rs", sha256 = "c03aa904fb7d95b839644917a4709f8055df2c71c071af5c22a1abe6a94d67b0" },
  { path = "spikes/assistant-eval/src/axes.rs", sha256 = "1c4dce3722787664103633086e303a9a35179e83f8490a1d3022032c71cad06a" },
  { path = "spikes/assistant-eval/tests/harness.rs", sha256 = "1425a42b8be0c16f0cdc6cb970bd55804339b8f5f9cc375eab628193c81f32f0" },
  { path = "spikes/assistant-eval/axes_report.py", sha256 = "1fdfbe79cca8acb10e33bf12cdce62b672472a013a4a7a540322b2ecb7646b71" },
  { path = "spikes/assistant-eval/order_report.py", sha256 = "9cf48092dd679916515ba8cebec77ff33a8a074c43e2548511706467c6262abb" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" }
]
captured = [
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::axis_questions_have_two_wordings_and_keys_at_the_cut", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" },
  { run = "51658924351", job = "vectors", test = "pneuma-assistant-eval::harness::all_four_readers_answer_each_axis_question_and_can_miss_a_date", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "python3 -B spikes/assistant-eval/axes_report.py target/measure", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Fourth audit's condition for keeping the index and the eval proposal. **Feeds** Its probes join the measures [E47-T04](../../epic-47-assistant-eval/tickets/E47-T04-full-run.md) reports over five years. It closes no earlier ticket. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Define each kind in the eval proposal first: what is asked, what counts as right, as stale and as false, and what a right abstention is when the profile holds no answer.
2. Generate them from the seed with no clock and no unseeded choice, in direct and paraphrased wording.
3. Score the vault, the recent window, the similarity store and the profile on them for seeds 47 and 1. These are the figures E59-T07 compares against.
4. Use made-up subjects and values only.

## Acceptance criteria

- [x] RULE-59-03. Behind a switch, the eval generates three more kinds of probe from the seed, each with its answer taken from the synthetic person's profile: a question across two subjects, a question about a stated past period, and a question about what changed between two dates. The vault and each baseline are scored on them. With the switch off the stream, the probes and every figure of the first run are byte-equal.

## Verification

```sh
hence query explain ready-axes-probes development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On 2026-12-25, Hence 0.7.0 on Linux concluded `ready-axes-probes` at `e0b3347`. The [comparison](../findings/03-axes-probes.md) over `ce8edfe` with Rust 1.100.1 on Windows scored all four readers on 1,128 extra questions. All four ordinary controls retained the first run's input and result hashes. The vault recalled 215/564 complete answers and gave no right silence on 564 controls. A missing score, a wrong subject or period in a key or a changed ordinary stream would overturn this result. Confirm the two new harness cases in the vectors report before closure.

[CI run 51658924351](https://github.com/Berigny/pneuma/actions/runs/51658924351) passed on `main` at `e0c792f`. The `vectors` cases checked the two wordings, answer keys and cut, and exercised all four readers on the questions and a missed date. The full comparison remains a local check.
